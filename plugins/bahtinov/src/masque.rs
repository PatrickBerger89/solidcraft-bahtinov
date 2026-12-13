//! L'entrée « Masque de Bahtinov / Bahtinov mask » : son formulaire en deux langues, sa réponse
//! au dialogue et la construction du masque.
//!
//! Le masque s'imprime à plat : la plaque des fentes sur le plateau (z = 0 à l'épaisseur), la
//! collerette ou le rebord vers le haut. Posé sur l'instrument, la plaque est devant l'objectif.
//!
//! Le pas des fentes vaut la focale divisée par le facteur de Bahtinov ; les fentes et les
//! barreaux entre elles ont chacun la moitié du pas.

use crate::grille::{self, Slots, P};
use crate::langue::{Lang, KEYS, LANG};
use crate::{Failure, Host};
use omicore::model::Run;
use omicore::outline::{polygon, Outline, Piece};
use omicore::schema::{above, choice, int, num, opt, Entry, Field, Opt, Params, Ty, When};
use omicore::sketch::{Plane, Sketch};
use serde_json::{json, Map, Value};

/// La plus fine fente (et le plus fin barreau) qu'on laisse imprimer, en mm.
pub const MIN_SLOT: f64 = 1.0;
/// Le moins de fentes qu'il faut dans la moitié du masque.
pub const MIN_SLOTS: usize = 3;
/// La taille courante de l'obstruction centrale, en part de l'ouverture : un Newton, un
/// Schmidt-Cassegrain.
pub const NEWTON_SHARE: f64 = 0.25;
pub const SCT_SHARE: f64 = 0.35;

/// L'obstruction proposée pour un instrument et une ouverture, au millimètre (0 pour une lunette).
pub fn typical_obstruction(instrument: &str, aperture: f64) -> f64 {
    match instrument {
        "newton" => (aperture * NEWTON_SHARE).round(),
        "sct" => (aperture * SCT_SHARE).round(),
        _ => 0.0,
    }
}

/// La longueur d'une languette au-delà de la plaque, et sa largeur, en mm.
pub const TAB_LEN: f64 = 8.0;
pub const TAB_W: f64 = 12.0;

const LANGS: [Opt; 2] = [opt("fr", "Français"), opt("en", "English")];

const INSTRUMENTS_FR: [Opt; 3] = [
    opt("refractor", "Lunette").image("pictures/instrument-lunette.png").tip("Un objectif à lentilles : rien ne cache le centre."),
    opt("newton", "Newton").image("pictures/instrument-newton.png").tip("Un miroir et un petit miroir secondaire au centre."),
    opt("sct", "Schmidt-Cassegrain").image("pictures/instrument-sct.png").tip("Un miroir et un secondaire au centre, souvent plus grand qu'un Newton."),
];

const INSTRUMENTS_EN: [Opt; 3] = [
    opt("refractor", "Refractor").image("pictures/instrument-lunette.png").tip("A lens objective: nothing blocks the centre."),
    opt("newton", "Newtonian").image("pictures/instrument-newton.png").tip("A mirror and a small secondary mirror in the centre."),
    opt("sct", "Schmidt-Cassegrain").image("pictures/instrument-sct.png").tip("A mirror and a secondary in the centre, often larger than a Newtonian's."),
];

const MOUNTS_FR: [Opt; 3] = [
    opt("cap", "Coiffe le tube").image("pictures/fixation-coiffe.png").tip("Une collerette entoure le bout du tube ou du pare-buée."),
    opt("plug", "Entre dans le tube").image("pictures/fixation-dans-le-tube.png").tip("Un rebord entre dans le tube ; la plaque repose sur le bout du tube."),
    opt("plate", "Plaque seule").image("pictures/fixation-plaque.png").tip("Un disque plat, à tenir ou à fixer soi-même."),
];

const MOUNTS_EN: [Opt; 3] = [
    opt("cap", "Over the tube").image("pictures/fixation-coiffe.png").tip("A collar goes round the end of the tube or the dew shield."),
    opt("plug", "Into the tube").image("pictures/fixation-dans-le-tube.png").tip("A rim goes into the tube; the plate rests on the tube's end."),
    opt("plate", "Plate only").image("pictures/fixation-plaque.png").tip("A flat disc, to hold or fix yourself."),
];

/// Les réglages dans une langue : clés, titres et explications de cette langue, conditions
/// entre réglages de cette langue.
pub fn fields(l: Lang) -> Vec<Field> {
    let k = |key: &'static str| l.k(key);
    let t = |fr: &'static str, en: &'static str| l.t(fr, en);
    let fixed = || When::OneOf(k("mount"), &["cap", "plug"]);
    vec![
        choice(k("instrument"), t("Instrument", "Instrument"), "refractor", if l == Lang::Fr { &INSTRUMENTS_FR } else { &INSTRUMENTS_EN })
            .help(t("Le type d'instrument : il dit s'il faut un disque plein au centre.", "The kind of instrument: it says whether a solid disc is needed in the centre."))
            .section(t("Instrument", "Instrument")),
        above(k("aperture"), t("Diamètre d'ouverture (mm)", "Aperture (mm)"), 80.0, 0.0, 1000.0)
            .help(t("Le diamètre utile de l'objectif ou du miroir, en mm : la zone des fentes.", "The clear diameter of the objective or mirror, in mm: the area of the slots.")),
        above(k("focal"), t("Focale (mm)", "Focal length (mm)"), 600.0, 0.0, 20000.0)
            .help(t("La focale de l'instrument, en mm, sans réducteur ni barlow.", "The instrument's focal length, in mm, without reducer or Barlow.")),
        num(k("obstruction"), t("Obstruction centrale (mm)", "Central obstruction (mm)"), 0.0, 0.0, 500.0)
            .help(t(
                "Le diamètre du miroir secondaire ou de son support, en mm : un disque plein au centre, où des fentes ne serviraient à rien. La fenêtre propose une taille courante (25 % de l'ouverture pour un Newton, 35 % pour un Schmidt-Cassegrain) : mettez celle de votre secondaire, mesurée. 0 reprend la taille courante.",
                "The diameter of the secondary mirror or its holder, in mm: a solid disc in the centre, where slots would be of no use. The window offers a usual size (25 % of the aperture for a Newtonian, 35 % for a Schmidt-Cassegrain): put your secondary's, measured. 0 goes back to the usual size.",
            ))
            .when(When::NoneOf(k("instrument"), &["refractor"])),
        num(k("factor"), t("Facteur de Bahtinov", "Bahtinov factor"), 150.0, 100.0, 250.0)
            .help(t(
                "Le pas des fentes vaut la focale divisée par ce facteur. 150 à 200 est courant ; plus petit, les fentes sont plus larges.",
                "The slots' pitch is the focal length divided by this factor. 150 to 200 is usual; smaller makes wider slots.",
            ))
            .section(t("Fentes", "Slots")),
        num(k("angle"), t("Angle des fentes inclinées (°)", "Angle of the tilted slots (°)"), 20.0, 10.0, 30.0)
            .help(t("L'angle entre les fentes des deux quarts et celles de la moitié, en degrés. 15 à 20 est courant.", "The angle between the slots of the two quarters and those of the half, in degrees. 15 to 20 is usual.")),
        num(k("bar"), t("Largeur des barres de séparation (mm)", "Width of the dividing bars (mm)"), 3.0, 1.0, 20.0)
            .help(t("La largeur des barres pleines entre la moitié et les deux quarts, en mm.", "The width of the solid bars between the half and the two quarters, in mm.")),
        choice(k("mount"), t("Fixation", "Mounting"), "cap", if l == Lang::Fr { &MOUNTS_FR } else { &MOUNTS_EN })
            .help(t("Comment le masque tient sur l'instrument.", "How the mask holds on the instrument."))
            .section(t("Fixation", "Mounting")),
        above(k("tube_out"), t("Diamètre extérieur du tube (mm)", "Tube outside diameter (mm)"), 96.0, 0.0, 1000.0)
            .help(t(
                "Le diamètre extérieur du tube ou du pare-buée que la collerette entoure, en mm. Mesurez-le au pied à coulisse.",
                "The outside diameter of the tube or dew shield the collar goes round, in mm. Measure it with calipers.",
            ))
            .when(When::Is(k("mount"), "cap")),
        above(k("tube_in"), t("Diamètre intérieur du tube (mm)", "Tube inside diameter (mm)"), 90.0, 0.0, 1000.0)
            .help(t("Le diamètre intérieur du tube ou du pare-buée où le rebord entre, en mm.", "The inside diameter of the tube or dew shield the rim goes into, in mm."))
            .when(When::Is(k("mount"), "plug")),
        num(k("clearance"), t("Jeu (mm)", "Clearance (mm)"), 0.4, 0.0, 3.0)
            .help(t("L'espace entre la collerette ou le rebord et le tube, en mm. 0,4 pour un masque qui se met sans forcer.", "The gap between the collar or rim and the tube, in mm. 0.4 for a mask that goes on without forcing."))
            .when(fixed()),
        num(k("collar_height"), t("Hauteur de la collerette ou du rebord (mm)", "Collar or rim height (mm)"), 12.0, 2.0, 100.0)
            .help(t("Sur quelle longueur la collerette ou le rebord tient le tube, en mm.", "How far along the tube the collar or rim holds it, in mm."))
            .when(fixed()),
        num(k("collar_wall"), t("Épaisseur de la collerette ou du rebord (mm)", "Collar or rim thickness (mm)"), 2.0, 0.8, 10.0)
            .help(t("L'épaisseur de la paroi de la collerette ou du rebord, en mm.", "The thickness of the collar's or rim's wall, in mm."))
            .when(fixed()),
        num(k("rim"), t("Largeur du bord (mm)", "Edge width (mm)"), 4.0, 1.0, 50.0)
            .help(t(
                "Plaque seule : la bordure pleine autour des fentes. Entre dans le tube : la partie de la plaque qui repose sur le bout du tube. En mm.",
                "Plate only: the solid border round the slots. Into the tube: the part of the plate that rests on the tube's end. In mm.",
            ))
            .when(When::OneOf(k("mount"), &["plate", "plug"])),
        num(k("thickness"), t("Épaisseur du masque (mm)", "Mask thickness (mm)"), 2.0, 0.8, 10.0)
            .help(t("L'épaisseur de la plaque des fentes, en mm.", "The thickness of the slotted plate, in mm."))
            .section(t("Impression", "Printing")),
        int(k("tabs"), t("Languettes", "Tabs"), 2, 0, 3)
            .help(t("Le nombre de languettes au bord de la plaque, pour retirer le masque. 0 pour aucune.", "The number of tabs on the plate's edge, to take the mask off. 0 for none.")),
    ]
}

/// Le formulaire de l'entrée : la langue en haut, puis les réglages français, puis les anglais,
/// chacun affiché seulement dans sa langue.
pub fn entry() -> Entry {
    let mut all = vec![choice(LANG, "Langue / Language", "fr", &LANGS).help("La langue de la fenêtre et des pièces.\nThe language of the window and the parts.")];
    for l in [Lang::Fr, Lang::En] {
        all.extend(fields(l).into_iter().map(|f| f.when(l.shown())));
    }
    Entry {
        name: "masque",
        title: "Masque de Bahtinov / Bahtinov mask",
        ribbon: "Masque / Mask",
        group: "Bahtinov",
        icon: "icons/masque.svg",
        job: false,
        read: false,
        hook: true,
        fields: all,
    }
}

/// Le formulaire « logique » : les réglages sous leurs clés françaises, sans la langue.
fn logical_entry() -> Entry {
    Entry { fields: fields(Lang::Fr), ..entry() }
}

/// Les valeurs de la langue `l`, sous les clés françaises.
fn logical(values: &Value, l: Lang) -> Value {
    let mut out = Map::new();
    for (fr, _) in KEYS {
        if let Some(v) = values.get(l.k(fr)).filter(|v| !v.is_null()) {
            out.insert(fr.to_owned(), v.clone());
        }
    }
    Value::Object(out)
}

/// La valeur par défaut d'un réglage, telle que la fenêtre l'envoie.
fn default_of(field: &Field) -> Value {
    match &field.ty {
        Ty::Num { default, .. } => json!(default),
        Ty::Int { default, .. } => json!(default),
        Ty::Choice { default, .. } => json!(default),
        Ty::Flag { default } => json!(default),
        _ => Value::Null,
    }
}

fn same(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => (x - y).abs() < 1e-9,
        _ => a == b,
    }
}

/// La réponse au dialogue (`dialog@0.1`), à chaque ouverture de la fenêtre et à chaque
/// changement : chaque réglage prend la valeur de son jumeau de l'autre langue, et un réglage
/// qui empêche de construire reçoit la raison, dans sa langue, sous son champ.
pub fn hook(values: &Value) -> Value {
    let mut out = Map::new();
    let declared = fields(Lang::Fr);
    let mut shown = [Map::new(), Map::new()];
    for (fr, en) in KEYS {
        let default = declared.iter().find(|f| f.key == fr).map(default_of).unwrap_or(Value::Null);
        let (vf, ve) = (values.get(fr).filter(|v| !v.is_null()), values.get(en).filter(|v| !v.is_null()));
        if let Some(ve) = ve {
            out.insert(fr.into(), json!({"value": ve}));
        }
        if let Some(vf) = vf {
            out.insert(en.into(), json!({"value": vf}));
        }
        let pick = |own: Option<&Value>, twin: Option<&Value>| match (own, twin) {
            (Some(o), Some(t)) if same(o, &default) && !same(t, &default) => Some(t.clone()),
            (Some(o), _) => Some(o.clone()),
            (None, t) => t.cloned(),
        };
        if let Some(v) = pick(vf, ve) {
            shown[0].insert(fr.into(), v);
        }
        if let Some(v) = pick(ve, vf) {
            shown[1].insert(fr.into(), v);
        }
    }
    // Un télescope sans obstruction donnée : la case prend la taille courante, dans les deux langues.
    for (i, l) in [Lang::Fr, Lang::En].into_iter().enumerate() {
        let instrument = shown[i].get("instrument").and_then(Value::as_str).unwrap_or("refractor").to_owned();
        let aperture = shown[i].get("aperture").and_then(Value::as_f64).unwrap_or(80.0);
        let given = shown[i].get("obstruction").and_then(Value::as_f64).unwrap_or(0.0);
        let typical = typical_obstruction(&instrument, aperture);
        if given <= 0.0 && typical > 0.0 {
            out.insert(l.k("obstruction").to_owned(), json!({"value": typical}));
            shown[i].insert("obstruction".into(), json!(typical));
        }
    }
    let logical = logical_entry();
    for (i, l) in [Lang::Fr, Lang::En].into_iter().enumerate() {
        let values = Value::Object(shown[i].clone());
        if let Err(Failure::Input(key, why)) = Params::check(&logical, &values).map_err(|e| said(e, l)).and_then(|p| plan(&p, l)) {
            let patch = out.entry(l.k(key).to_owned()).or_insert_with(|| json!({}));
            patch["hint"] = json!(why);
        }
    }
    Value::Object(out)
}

/// Un refus du contrôle des bornes dit dans la langue `l`.
fn said(e: Failure, l: Lang) -> Failure {
    match e {
        Failure::Input(key, why) => Failure::Input(key, l.bounds(&why)),
        other => other,
    }
}

fn round(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

fn round4(x: f64) -> f64 {
    (x * 10000.0).round() / 10000.0
}

/// La fixation du masque sur l'instrument.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mount {
    /// Une collerette autour du tube : ses rayons intérieur et extérieur, sa hauteur.
    Cap { rin: f64, rout: f64, height: f64 },
    /// Un rebord dans le tube : ses rayons intérieur et extérieur, sa hauteur.
    Plug { rin: f64, rout: f64, height: f64 },
    /// Une plaque seule.
    Plate,
}

/// Ce que l'entrée fabrique, tiré des valeurs du formulaire et vérifié avant tout changement du
/// dessin.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub lang: Lang,
    pub instrument: &'static str,
    /// Le rayon de l'ouverture, celui de l'obstruction centrale (0 sans disque).
    pub ra: f64,
    pub rc: f64,
    pub focal: f64,
    pub factor: f64,
    pub angle: f64,
    pub bar: f64,
    pub pitch: f64,
    pub slot: f64,
    pub thickness: f64,
    pub mount: Mount,
    /// Le rayon de la plaque.
    pub rplate: f64,
    pub tabs: u32,
    pub slots: Slots,
}

/// Le plan du masque, ou le réglage qui l'empêche et pourquoi, dans la langue `l`.
pub fn plan(p: &Params, l: Lang) -> Result<Plan, Failure> {
    let refuse = |key: &'static str, why: String| Err(Failure::Input(key, why));
    let instrument = match p.choice("instrument") {
        "newton" => "newton",
        "sct" => "sct",
        _ => "refractor",
    };
    let (ra, focal, factor, angle, bar, thickness) = (p.num("aperture") / 2.0, p.num("focal"), p.num("factor"), p.num("angle"), p.num("bar"), p.num("thickness"));
    // Un télescope a toujours un secondaire : sans taille donnée, la taille courante.
    let given = p.num("obstruction");
    let rc = if given > 0.0 { given } else { typical_obstruction(instrument, 2.0 * ra) } / 2.0;
    let rc = if instrument == "refractor" { 0.0 } else { rc };
    let pitch = focal / factor;
    let slot = pitch / 2.0;
    if slot < MIN_SLOT - 1e-9 {
        let most = focal / (2.0 * MIN_SLOT);
        return if most < 100.0 {
            refuse(
                "focal",
                match l {
                    Lang::Fr => format!("avec cette focale, les fentes feraient au plus {} mm ; il en faut 1 au moins pour l'impression : ce masque demande une focale de 200 mm au moins", l.n(focal / 200.0)),
                    Lang::En => format!("with this focal length the slots would be {} mm at most; printing needs 1 at least: this mask needs a focal length of 200 mm or more", l.n(focal / 200.0)),
                },
            )
        } else {
            refuse(
                "factor",
                match l {
                    Lang::Fr => format!("les fentes feraient {} mm, trop fines pour l'impression (1 mm au moins) : prenez un facteur de {} au plus", l.n(slot), most.floor()),
                    Lang::En => format!("the slots would be {} mm, too thin to print (1 mm at least): use a factor of {} at most", l.n(slot), most.floor()),
                },
            )
        };
    }
    if bar >= ra {
        return refuse(
            "bar",
            match l {
                Lang::Fr => format!("les barres de séparation doivent être plus étroites que le rayon de l'ouverture ({} mm)", l.n(ra)),
                Lang::En => format!("the dividing bars must be narrower than the aperture's radius ({} mm)", l.n(ra)),
            },
        );
    }
    if rc > 0.0 && rc > ra - 2.0 * pitch {
        let most = 2.0 * (ra - 2.0 * pitch);
        return refuse(
            "obstruction",
            match l {
                Lang::Fr if most > 0.0 => format!("le disque central laisse trop peu de place aux fentes : {} mm au plus", l.n(most)),
                Lang::Fr => "le disque central ne laisse pas de place aux fentes".to_owned(),
                Lang::En if most > 0.0 => format!("the central disc leaves too little room for the slots: {} mm at most", l.n(most)),
                Lang::En => "the central disc leaves no room for the slots".to_owned(),
            },
        );
    }
    let slots = grille::slots(ra, rc, bar, pitch, slot, angle);
    if slots.half.len() < MIN_SLOTS {
        return refuse(
            "factor",
            match l {
                Lang::Fr => format!("seulement {} fente(s) dans la moitié du masque, il en faut {MIN_SLOTS} au moins : montez le facteur, ou la focale si elle est plus longue", slots.half.len()),
                Lang::En => format!("only {} slot(s) in the mask's half, it needs {MIN_SLOTS} at least: raise the factor, or the focal length if it is longer", slots.half.len()),
            },
        );
    }
    let clearance = p.num("clearance");
    let (wall, height) = (p.num("collar_wall"), p.num("collar_height"));
    let (mount, rplate) = match p.choice("mount") {
        "cap" => {
            let tube = p.num("tube_out");
            if 2.0 * ra > tube + 1e-9 {
                return refuse(
                    "aperture",
                    match l {
                        Lang::Fr => format!("l'ouverture dépasse le diamètre extérieur du tube ({} mm)", l.n(tube)),
                        Lang::En => format!("the aperture is wider than the tube's outside diameter ({} mm)", l.n(tube)),
                    },
                );
            }
            let rin = tube / 2.0 + clearance;
            (Mount::Cap { rin, rout: rin + wall, height }, rin + wall)
        }
        "plug" => {
            let tube = p.num("tube_in");
            let rout = tube / 2.0 - clearance;
            let rin = rout - wall;
            if ra > rin + 1e-9 {
                return refuse(
                    "aperture",
                    match l {
                        Lang::Fr if rin > 0.0 => format!("avec ce rebord, l'ouverture fait au plus {} mm : le diamètre intérieur du tube moins le jeu et l'épaisseur du rebord, de chaque côté", l.n(2.0 * rin)),
                        Lang::Fr => "le rebord est plus épais que le rayon du tube".to_owned(),
                        Lang::En if rin > 0.0 => format!("with this rim the aperture is {} mm at most: the tube's inside diameter less the clearance and the rim's thickness on each side", l.n(2.0 * rin)),
                        Lang::En => "the rim is thicker than the tube's radius".to_owned(),
                    },
                );
            }
            (Mount::Plug { rin, rout, height }, tube / 2.0 + p.num("rim"))
        }
        _ => (Mount::Plate, ra + p.num("rim")),
    };
    Ok(Plan { lang: l, instrument, ra, rc, focal, factor, angle, bar, pitch, slot, thickness, mount, rplate, tabs: p.int("tabs"), slots })
}

/// Le nom du masque : son ouverture et sa focale.
pub fn name(plan: &Plan) -> String {
    let n = |x: f64| Lang::En.n(x);
    format!("{} D{} F{}", plan.lang.t("Masque de Bahtinov", "Bahtinov mask"), n(2.0 * plan.ra), n(plan.focal))
}

/// Une languette au bord d'une plaque de rayon `r`, dans la direction `a` (radians) : un
/// rectangle qui entre de 1 mm dans la plaque, terminé par un demi-cercle.
pub fn tab(r: f64, a: f64) -> Vec<Piece> {
    let (c, s) = (a.cos(), a.sin());
    let turn = |p: P| [round4(p[0] * c - p[1] * s), round4(p[0] * s + p[1] * c)];
    let hw = TAB_W / 2.0;
    let (r0, r1) = (r - 1.0, r + TAB_LEN - hw);
    vec![
        Piece::Line(vec![turn([r1, hw]), turn([r0, hw]), turn([r0, -hw]), turn([r1, -hw])]),
        Piece::Arc { c: turn([r1, 0.0]), a: turn([r1, -hw]), b: turn([r1, hw]) },
    ]
}

/// Les directions des languettes, en radians : de part et d'autre sur l'axe X pour deux, tous
/// les 120° depuis le haut pour trois.
pub fn tab_angles(n: u32) -> Vec<f64> {
    match n {
        0 => vec![],
        1 => vec![0.0],
        2 => vec![0.0, std::f64::consts::PI],
        _ => (0..n).map(|k| std::f64::consts::FRAC_PI_2 + k as f64 * std::f64::consts::TAU / n as f64).collect(),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Op {
    New,
    Join,
    Cut,
}

/// Extrude `outline`, tracé à la hauteur `z`, sur `distance` vers le haut.
fn extrude(run: &mut Run, part: &str, what: &str, z: f64, outline: &Outline, distance: f64, op: Op) -> Result<(), Failure> {
    let sketch = run.sketch(&Sketch::of(format!("{part} {what} 0"), Plane::Across(round4(z)), outline))?;
    let word = match op {
        Op::New => "new",
        Op::Join => "join",
        Op::Cut => "cut",
    };
    let mut args = json!({"sketch": sketch, "distance": round4(distance), "operation": word, "name": format!("{part} {what}")});
    if op == Op::New {
        args["body_name"] = json!(part);
    } else {
        args["targets"] = json!([run.body()]);
    }
    run.feature("solid.extrude", args)?;
    Ok(())
}

fn circle(r: f64) -> Piece {
    Piece::Circle { c: [0.0, 0.0], r: round4(r) }
}

/// Le plan du masque que donnent les valeurs du formulaire, dans l'une ou l'autre langue, ou le
/// réglage qui l'empêche (sous sa clé dans cette langue) et pourquoi.
pub fn check(values: &Value) -> Result<Plan, Failure> {
    let l = Lang::of(values);
    let entry = logical_entry();
    let values = logical(values, l);
    let at = |e: Failure| match e {
        Failure::Input(key, why) => Failure::Input(l.k(key), why),
        other => other,
    };
    let p = Params::check(&entry, &values).map_err(|e| at(said(e, l)))?;
    plan(&p, l).map_err(at)
}

/// Construit le masque dans la langue que nomment les valeurs. Les valeurs sont celles du
/// formulaire, dans l'une ou l'autre langue.
pub fn build(host: &mut dyn Host, values: &Value) -> Result<Value, Failure> {
    let plan = check(values)?;
    let l = plan.lang;
    let stem = name(&plan);
    let e = plan.thickness;
    let mut run = Run::start_in_design(host, &[stem.clone()], "XY")?;
    let (_, part) = run.part(&stem)?;
    extrude(&mut run, &part, l.t("plaque", "plate"), 0.0, &vec![circle(plan.rplate)], e, Op::New)?;
    let slots: Outline = plan.slots.all().map(|s| polygon(&s.iter().map(|q| [round4(q[0]), round4(q[1])]).collect::<Vec<_>>())).collect();
    extrude(&mut run, &part, l.t("fentes", "slots"), -0.5, &slots, e + 1.0, Op::Cut)?;
    extrude(&mut run, &part, l.t("bord de l'ouverture", "aperture edge"), 0.0, &vec![circle(plan.rplate), circle(plan.ra)], e, Op::Join)?;
    if plan.rc > 0.0 {
        extrude(&mut run, &part, l.t("disque central", "central disc"), 0.0, &vec![circle(plan.rc)], e, Op::Join)?;
    }
    match plan.mount {
        Mount::Cap { rin, rout, height } => extrude(&mut run, &part, l.t("collerette", "collar"), e, &vec![circle(rout), circle(rin)], height, Op::Join)?,
        Mount::Plug { rin, rout, height } => extrude(&mut run, &part, l.t("rebord", "rim"), e, &vec![circle(rout), circle(rin)], height, Op::Join)?,
        Mount::Plate => {}
    }
    if plan.tabs > 0 {
        let tabs: Outline = tab_angles(plan.tabs).into_iter().flat_map(|a| tab(plan.rplate, a)).collect();
        extrude(&mut run, &part, l.t("languettes", "tabs"), 0.0, &tabs, e, Op::Join)?;
    }
    let mut out = json!({
        "mask": stem,
        "aperture_mm": round(2.0 * plan.ra),
        "focal_mm": round(plan.focal),
        "pitch_mm": round(plan.pitch),
        "slot_mm": round(plan.slot),
        "bar_between_slots_mm": round(plan.pitch - plan.slot),
        "slots": {"half": plan.slots.half.len(), "right_quarter": plan.slots.right.len(), "left_quarter": plan.slots.left.len()},
        "tilt_deg": round(plan.angle),
        "plate_diameter_mm": round(2.0 * plan.rplate),
    });
    if plan.rc > 0.0 {
        out["central_disc_mm"] = json!(round(2.0 * plan.rc));
    }
    match plan.mount {
        Mount::Cap { rin, height, .. } => out["collar"] = json!({"inside_diameter_mm": round(2.0 * rin), "height_mm": round(height)}),
        Mount::Plug { rout, height, .. } => out["rim"] = json!({"outside_diameter_mm": round(2.0 * rout), "height_mm": round(height)}),
        Mount::Plate => {}
    }
    run.finish(&mut out)?;
    Ok(out)
}
