//! La grille du masque, vue de dessus : les fentes des trois zones, en polygones.
//!
//! L'ouverture (rayon `ra`) est partagée par une barre pleine le long de l'axe X : au-dessus, la
//! moitié dont les fentes suivent X ; au-dessous, deux quarts séparés par une barre le long de -Y,
//! dont les fentes sont inclinées de +θ (à droite) et de -θ (à gauche). Chaque zone donne ainsi
//! une aigrette : celle de la moitié passe entre les deux autres quand la mise au point est faite.
//!
//! Chaque fente est une bande de la largeur demandée, coupée aux bords de sa zone et à un
//! polygone un peu plus grand que l'ouverture. L'anneau plein autour de l'ouverture et le disque
//! de l'obstruction centrale sont remis par-dessus ensuite : ce sont eux qui bornent les fentes
//! en arcs de cercle exacts.

pub type P = [f64; 2];

/// La plus petite ouverture qu'on garde au bout d'une fente, en mm : une fente qui n'entre pas
/// plus loin dans l'ouverture est laissée de côté.
pub const MIN_OPEN: f64 = 0.5;
/// De combien le polygone qui borne les fentes dépasse l'ouverture, en mm.
pub const OVER: f64 = 0.3;
/// Le nombre de côtés de ce polygone.
const SIDES: usize = 72;

/// Garde la partie du polygone convexe `poly` où `n·p <= c`.
pub fn clip(poly: &[P], n: P, c: f64) -> Vec<P> {
    let mut out = Vec::new();
    let side = |p: &P| n[0] * p[0] + n[1] * p[1] - c;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (sa, sb) = (side(&a), side(&b));
        if sa <= 0.0 {
            out.push(a);
        }
        if (sa < 0.0 && sb > 0.0) || (sa > 0.0 && sb < 0.0) {
            let t = sa / (sa - sb);
            out.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
        }
    }
    out
}

/// L'aire d'un polygone, positive s'il tourne dans le sens trigonométrique.
pub fn area(poly: &[P]) -> f64 {
    let n = poly.len();
    (0..n).map(|i| poly[i][0] * poly[(i + 1) % n][1] - poly[(i + 1) % n][0] * poly[i][1]).sum::<f64>() / 2.0
}

/// La distance de l'origine au polygone convexe `poly` (0 s'il la contient).
pub fn distance_to_origin(poly: &[P]) -> f64 {
    let n = poly.len();
    let inside = (0..n).all(|i| {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        a[0] * b[1] - a[1] * b[0] >= 0.0
    });
    if inside {
        return 0.0;
    }
    (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let len2 = d[0] * d[0] + d[1] * d[1];
            let t = if len2 > 0.0 { (-(a[0] * d[0] + a[1] * d[1]) / len2).clamp(0.0, 1.0) } else { 0.0 };
            (a[0] + t * d[0]).hypot(a[1] + t * d[1])
        })
        .fold(f64::INFINITY, f64::min)
}

/// Les fentes du masque : celles de la moitié, du quart droit et du quart gauche.
#[derive(Clone, Debug, PartialEq)]
pub struct Slots {
    pub half: Vec<Vec<P>>,
    pub right: Vec<Vec<P>>,
    pub left: Vec<Vec<P>>,
}

impl Slots {
    pub fn all(&self) -> impl Iterator<Item = &Vec<P>> {
        self.half.iter().chain(&self.right).chain(&self.left)
    }

    pub fn count(&self) -> usize {
        self.half.len() + self.right.len() + self.left.len()
    }
}

/// Les fentes d'une ouverture de rayon `ra` : barres de séparation de largeur `bar`, pas `pitch`,
/// fentes de largeur `slot`, quarts inclinés de `theta_deg`, obstruction centrale de rayon `rc`
/// (une fente tout entière dans ce disque est laissée de côté).
pub fn slots(ra: f64, rc: f64, bar: f64, pitch: f64, slot: f64, theta_deg: f64) -> Slots {
    let h = bar / 2.0;
    // Le polygone qui borne toutes les fentes : un peu plus grand que l'ouverture, assez petit
    // pour rester dans la plaque.
    let r1 = ra + OVER;
    let bound: Vec<(P, f64)> = (0..SIDES)
        .map(|i| {
            let a = (i as f64 + 0.5) * std::f64::consts::TAU / SIDES as f64;
            ([a.cos(), a.sin()], r1)
        })
        .collect();
    let keep = |poly: Vec<P>| -> Option<Vec<P>> {
        let poly = bound.iter().fold(poly, |p, (n, c)| if p.len() < 3 { p } else { clip(&p, *n, *c) });
        if poly.len() < 3 || area(&poly).abs() < 1e-6 {
            return None;
        }
        if distance_to_origin(&poly) > ra - slot.max(MIN_OPEN) {
            return None;
        }
        if rc > 0.0 && poly.iter().all(|p| p[0].hypot(p[1]) <= rc) {
            return None;
        }
        Some(poly)
    };

    // La moitié du haut : des bandes y ∈ [c, c + slot], la première contre la barre.
    let mut half = Vec::new();
    let mut c = h;
    while c <= ra - slot.max(MIN_OPEN) {
        let top = c + slot;
        let rect = vec![[-r1, c], [r1, c], [r1, top], [-r1, top]];
        if let Some(p) = keep(rect) {
            half.push(p);
        }
        c += pitch;
    }

    // Le quart droit (x ≥ h, y ≤ -h) : des bandes n·p ∈ [c, c + slot], n normale à la direction
    // (cos θ, sin θ). Elles partent du coin intérieur du quart.
    let t = theta_deg.to_radians();
    let n = [-t.sin(), t.cos()];
    let dot = |p: P| n[0] * p[0] + n[1] * p[1];
    let quarter = vec![[h, -r1], [r1, -r1], [r1, -h], [h, -h]];
    let (lo, hi) = quarter.iter().map(|p| dot(*p)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
    let start = dot([h, -h]);
    let k0 = ((lo - slot - start) / pitch).floor() as i64;
    let k1 = ((hi - start) / pitch).ceil() as i64;
    let mut right = Vec::new();
    for k in k0..=k1 {
        let c = start + k as f64 * pitch;
        let strip = clip(&clip(&quarter, n, c + slot), [-n[0], -n[1]], -c);
        if strip.len() < 3 {
            continue;
        }
        if let Some(p) = keep(strip) {
            right.push(p);
        }
    }
    // Le quart gauche : le droit vu dans un miroir (x → -x), dans le même sens de parcours.
    let left = right.iter().map(|p| p.iter().rev().map(|q| [-q[0], q[1]]).collect()).collect();
    Slots { half, right, left }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoupe_un_carre() {
        let square = vec![[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
        let cut = clip(&square, [1.0, 0.0], 1.0);
        assert!((area(&cut) - 2.0).abs() < 1e-12);
        assert_eq!(distance_to_origin(&[[1.0, 1.0], [2.0, 1.0], [2.0, 2.0], [1.0, 2.0]]), 2f64.sqrt());
        assert_eq!(distance_to_origin(&[[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]), 0.0);
    }

    #[test]
    fn fentes_d_un_masque_de_80() {
        // 80 mm, focale 600, facteur 150 : pas de 4 mm, fentes de 2.
        let s = slots(40.0, 0.0, 3.0, 4.0, 2.0, 20.0);
        // Moitié : bandes depuis y = 1,5 tous les 4 mm, tant qu'elles entrent de 0,5 mm.
        assert_eq!(s.half.len(), 10);
        assert_eq!(s.right.len(), s.left.len());
        assert!(s.right.len() >= 8, "{}", s.right.len());
        for p in s.all() {
            assert!(area(p) > 0.0, "sens de parcours");
            assert!(p.iter().all(|q| q[0].hypot(q[1]) <= (40.0 + OVER) / (std::f64::consts::PI / 72.0).cos() + 1e-9));
        }
        // Les fentes d'un quart restent dans leur quart, hors des barres.
        for p in &s.right {
            assert!(p.iter().all(|q| q[0] >= 1.5 - 1e-9 && q[1] <= -1.5 + 1e-9));
        }
        for p in &s.left {
            assert!(p.iter().all(|q| q[0] <= -1.5 + 1e-9 && q[1] <= -1.5 + 1e-9));
        }
        for p in &s.half {
            assert!(p.iter().all(|q| q[1] >= 1.5 - 1e-9));
        }
    }

    #[test]
    fn largeur_des_fentes_inclinees() {
        // Une fente du quart droit loin des bords a la largeur demandée, perpendiculairement à
        // sa direction.
        let s = slots(60.0, 0.0, 3.0, 5.0, 2.5, 20.0);
        let n = [-(20f64.to_radians().sin()), 20f64.to_radians().cos()];
        let widths: Vec<f64> = s
            .right
            .iter()
            .map(|p| {
                let d: Vec<f64> = p.iter().map(|q| n[0] * q[0] + n[1] * q[1]).collect();
                d.iter().cloned().fold(f64::NEG_INFINITY, f64::max) - d.iter().cloned().fold(f64::INFINITY, f64::min)
            })
            .collect();
        assert!(widths.iter().filter(|w| (*w - 2.5).abs() < 1e-9).count() >= 5, "{widths:?}");
        assert!(widths.iter().all(|w| *w <= 2.5 + 1e-9));
    }

    #[test]
    fn obstruction_centrale() {
        let without = slots(100.0, 0.0, 3.0, 5.0, 2.5, 20.0);
        let with = slots(100.0, 40.0, 3.0, 5.0, 2.5, 20.0);
        // Dans la moitié, chaque bande coupe l'anneau : aucune n'est laissée.
        assert_eq!(with.half.len(), without.half.len());
        // Dans les quarts, les bandes du coin, tout entières dans le disque, le sont.
        assert!(with.right.len() < without.right.len());
    }
}
