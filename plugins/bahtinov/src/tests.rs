//! Les commandes envoyées, vérifiées avec le faux hôte d'omicore, les refus dans chaque langue,
//! la réponse au dialogue et la modification d'un masque.

use super::*;
use omicore::fake::Plugin;
use serde_json::{json, Value};
use std::collections::HashMap;

pub(crate) struct Masque;

impl Plugin for Masque {
    const COMMANDS: &'static [&'static str] = &COMMANDS;
}

type Fake = omicore::fake::Fake<Masque>;

#[derive(Default)]
struct Memory(HashMap<String, Value>);

impl Prefs for Memory {
    fn get(&mut self, key: &str) -> Option<Value> {
        self.0.get(key).cloned()
    }
    fn set(&mut self, key: &str, value: Value) {
        self.0.insert(key.to_owned(), value);
    }
}

fn built(params: Value) -> (Fake, Value) {
    let mut h = Fake::default();
    let out = execute(&mut h, &mut Memory::default(), &mut panneau::NoUi, "masque", &params).unwrap_or_else(|e| panic!("{params}: {e:?}"));
    (h, out)
}

/// Le réglage qu'un refus nomme et sa raison, après avoir vérifié que rien n'a touché au dessin.
fn refused(params: Value) -> (&'static str, String) {
    let mut h = Fake::default();
    match execute(&mut h, &mut Memory::default(), &mut panneau::NoUi, "masque", &params) {
        Err(Failure::Input(field, why)) => {
            let changed: Vec<&str> = h.names().into_iter().filter(|c| !edit::READS.contains(c) && !c.starts_with("storage.get")).collect();
            assert!(changed.is_empty(), "{params} : refus après {changed:?}");
            (field, why)
        }
        other => panic!("{params}: {other:?}"),
    }
}

/// Les noms des extrusions envoyées.
fn extrusions(h: &Fake) -> Vec<String> {
    h.calls.iter().filter(|(c, _)| c == "solid.extrude").map(|(_, a)| a["name"].as_str().unwrap_or("").to_owned()).collect()
}

use omicore::edit;

#[test]
fn manifeste() {
    assert_eq!(EDIT.commands(&OWN), COMMANDS.to_vec());
    let json: Value = serde_json::from_str(&plugin_json()).unwrap();
    assert_eq!(json["updates"], serde_json::json!({"github": "PatrickBerger89/solidcraft-bahtinov"}));
    assert!(json["capabilities"].as_array().unwrap().contains(&json!("user-storage@0.1")));
    let text = plugin_json();
    assert!(!text.contains("omigamedev"), "lien du mode d'emploi");
}

#[test]
fn lunette_par_defaut() {
    let (h, out) = built(json!({}));
    assert_eq!(h.bodies().len(), 1, "{:?}", h.bodies());
    assert_eq!(out["mask"], "Masque de Bahtinov D80 F600");
    assert_eq!(out["pitch_mm"], 4.0);
    assert_eq!(out["slot_mm"], 2.0);
    assert_eq!(out["slots"]["half"], 10);
    assert!(out.get("central_disc_mm").is_none());
    assert_eq!(out["collar"]["inside_diameter_mm"], 96.8);
    let names = extrusions(&h);
    assert_eq!(names.len(), 5, "{names:?}");
    assert!(names[0].ends_with("plaque") && names[1].ends_with("fentes") && names[3].ends_with("collerette") && names[4].ends_with("languettes"), "{names:?}");
}

#[test]
fn chaque_fixation() {
    let (h, out) = built(json!({"lang": "en", "mount_en": "plug", "tabs_en": 3}));
    assert_eq!(out["mask"], "Bahtinov mask D80 F600");
    assert_eq!(out["rim"]["outside_diameter_mm"], 89.2);
    assert_eq!(out["plate_diameter_mm"], 98.0);
    assert!(extrusions(&h).iter().any(|n| n.ends_with(" rim")));
    let (h, out) = built(json!({"mount": "plate", "tabs": 0}));
    assert_eq!(out["plate_diameter_mm"], 88.0);
    assert_eq!(extrusions(&h).len(), 3);
}

#[test]
fn telescope_avec_obstruction() {
    let (h, out) = built(json!({"instrument": "newton", "aperture": 200, "focal": 1000, "obstruction": 50, "tube_out": 230}));
    assert_eq!(out["central_disc_mm"], 50.0);
    assert!(extrusions(&h).iter().any(|n| n.ends_with("disque central")));
    // Un télescope sans obstruction donnée prend la taille courante : 25 % pour un Newton, 35 %
    // pour un Schmidt-Cassegrain.
    let (_, out) = built(json!({"instrument": "newton", "aperture": 200, "focal": 1000, "tube_out": 230}));
    assert_eq!(out["central_disc_mm"], 50.0);
    let (_, out) = built(json!({"lang": "en", "instrument_en": "sct", "aperture_en": 203, "focal_en": 2032, "factor_en": 200, "tube_out_en": 228, "obstruction_en": 0}));
    assert_eq!(out["central_disc_mm"], 71.0);
    // Une lunette ne prend pas l'obstruction, même donnée.
    let (_, out) = built(json!({"instrument": "refractor", "obstruction": 30}));
    assert!(out.get("central_disc_mm").is_none());
}

#[test]
fn refus() {
    let (k, why) = refused(json!({"focal": 150}));
    assert_eq!(k, "focal");
    assert!(why.contains("200 mm au moins"), "{why}");
    let (k, why) = refused(json!({"focal": 400, "factor": 250}));
    assert_eq!(k, "factor");
    assert!(why.contains("facteur de 200 au plus"), "{why}");
    let (k, why) = refused(json!({"lang": "en", "focal_en": 400, "factor_en": 250}));
    assert_eq!(k, "factor_en");
    assert!(why.contains("factor of 200 at most"), "{why}");
    let (k, _) = refused(json!({"aperture": 120}));
    assert_eq!(k, "aperture");
    let (k, why) = refused(json!({"mount": "plug", "tube_in": 82}));
    assert_eq!(k, "aperture");
    assert!(why.contains("77,2 mm"), "{why}");
    let (k, _) = refused(json!({"instrument": "sct", "obstruction": 70}));
    assert_eq!(k, "obstruction");
    let (k, why) = refused(json!({"aperture": -3}));
    assert_eq!(k, "aperture");
    assert!(why.contains("plus de"), "{why}");
}

#[test]
fn dialogue() {
    let mut h = Fake::default();
    let mut m = Memory::default();
    // Une valeur passe dans l'autre langue, et la raison d'un refus s'affiche sous son champ.
    let out = update_fields(&mut h, &mut m, "masque", &json!({"lang": "fr", "focal": 150, "aperture": 80})).unwrap();
    assert_eq!(out["focal_en"]["value"], 150);
    assert!(out["focal"]["hint"].as_str().unwrap().contains("200 mm au moins"), "{out}");
    assert!(out["focal_en"]["hint"].as_str().unwrap().contains("200 mm or more"), "{out}");
    // Passer à un télescope remplit l'obstruction, dans les deux langues.
    let out = update_fields(&mut h, &mut m, "masque", &json!({"lang": "fr", "instrument": "newton", "aperture": 200, "obstruction": 0})).unwrap();
    assert_eq!(out["obstruction"]["value"], 50.0, "{out}");
    assert_eq!(out["obstruction_en"]["value"], 50.0, "{out}");
    // Une taille donnée reste.
    let out = update_fields(&mut h, &mut m, "masque", &json!({"lang": "fr", "instrument": "sct", "aperture": 200, "obstruction": 64})).unwrap();
    assert_eq!(out["obstruction_en"]["value"], 64, "{out}");
    // La dernière langue employée est retenue.
    execute(&mut h, &mut m, &mut panneau::NoUi, "masque", &json!({"lang": "en"})).unwrap();
    let out = update_fields(&mut h, &mut m, "masque", &json!({})).unwrap();
    assert_eq!(out["lang"]["default"], "en");
}

#[test]
fn modification_sur_place() {
    let mut h = Fake::default();
    let mut m = Memory::default();
    let out = execute(&mut h, &mut m, &mut panneau::NoUi, "masque", &json!({"aperture": 80})).unwrap();
    let key = out["record"].clone();
    assert!(!key.is_null(), "{out}");
    let before = h.bodies().len();
    let out = execute(&mut h, &mut m, &mut panneau::NoUi, "masque", &json!({"aperture": 70, "op": key})).unwrap();
    assert_eq!(h.bodies().len(), before, "le masque change sur place : {out}");
    assert_eq!(out["aperture_mm"], 70.0);
}

/// Un panneau qui garde ses données et dit s'il a été affiché.
#[derive(Default)]
struct Board {
    data: HashMap<String, Value>,
    shown: bool,
}

impl panneau::Ui for Board {
    fn set(&mut self, data: &[(String, Value)]) {
        for (k, v) in data {
            self.data.insert(k.clone(), v.clone());
        }
    }
    fn show(&mut self) {
        self.shown = true;
    }
}

fn case(key: &str, value: f64) -> Value {
    json!({"panel": panneau::PANEL, "event": "change", "path": format!("{}/{key}", panneau::BIND), "row": null, "value": value})
}

#[test]
fn manifeste_du_panneau() {
    let json: Value = serde_json::from_str(&plugin_json()).unwrap();
    assert!(json["capabilities"].as_array().unwrap().contains(&json!("ui@0.1")));
    assert_eq!(json["runtime"]["ui"], panneau::declarations());
    let names: Vec<&str> = json["runtime"]["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["masque", "afficher", "panneau"]);
    assert!(!plugin_json().contains("icons/edit.svg"), "pas de bouton Modifier");
    assert_eq!(json["runtime"]["ribbon_groups"][0]["entries"], json!(["masque", "afficher"]));
}

#[test]
fn panneau_sans_masque_puis_avec() {
    let (mut h, mut m, mut b) = (Fake::default(), Memory::default(), Board::default());
    execute(&mut h, &mut m, &mut b, "afficher", &json!({})).unwrap();
    assert!(b.shown);
    assert!(b.data["/masque/etat"].as_str().unwrap().starts_with("Aucun masque"), "{:?}", b.data);
    assert_eq!(b.data["/masque/aperture"], 80.0);
    // La première case changée fait un masque.
    execute(&mut h, &mut m, &mut b, "panneau", &case("aperture", 70.0)).unwrap();
    assert_eq!(h.bodies().len(), 1);
    assert_eq!(b.data["/masque/aperture"], 70.0);
    assert_eq!(b.data["/masque/etat"], "Masque de Bahtinov D70 F600 : pas de 4 mm, fentes de 2 mm");
    // La suivante le refait sur place.
    execute(&mut h, &mut m, &mut b, "panneau", &case("focal", 900.0)).unwrap();
    assert_eq!(h.bodies().len(), 1, "{:?}", h.bodies());
    assert_eq!(b.data["/masque/focal"], 900.0);
    assert_eq!(b.data["/masque/aperture"], 70.0);
    assert!(b.data["/masque/etat"].as_str().unwrap().contains("D70 F900 : pas de 6 mm"), "{:?}", b.data);
}

#[test]
fn panneau_refus() {
    let (mut h, mut m, mut b) = (Fake::default(), Memory::default(), Board::default());
    execute(&mut h, &mut m, &mut b, "masque", &json!({"lang": "fr"})).unwrap();
    assert!(b.data["/masque/etat"].as_str().unwrap().contains("D80 F600"), "le panneau suit la fenêtre : {:?}", b.data);
    let bodies = h.bodies();
    // Une focale trop courte : le masque reste, la case revient, le panneau dit pourquoi.
    let out = execute(&mut h, &mut m, &mut b, "panneau", &case("focal", 150.0)).unwrap();
    assert!(out["refused"].as_str().unwrap().contains("200 mm au moins"), "{out}");
    assert_eq!(b.data["/masque/focal"], 600.0);
    assert_eq!(b.data["/masque/etat"], out["refused"]);
    assert_eq!(h.bodies(), bodies);
    // Un réglage qui ne sert pas avec cette fixation.
    let out = execute(&mut h, &mut m, &mut b, "panneau", &case("tube_in", 90.0)).unwrap();
    assert!(out["refused"].as_str().unwrap().contains("Entre dans le tube"), "{out}");
}

#[test]
fn panneau_en_anglais() {
    let (mut h, mut m, mut b) = (Fake::default(), Memory::default(), Board::default());
    execute(&mut h, &mut m, &mut b, "masque", &json!({"lang": "en", "mount_en": "plate"})).unwrap();
    execute(&mut h, &mut m, &mut b, "panneau", &case("tabs", 3.4)).unwrap();
    assert_eq!(b.data["/masque/tabs"], 3);
    assert_eq!(b.data["/masque/etat"], "Bahtinov mask D80 F600: pitch 4 mm, slots 2 mm");
    let out = execute(&mut h, &mut m, &mut b, "panneau", &case("tube_out", 100.0)).unwrap();
    assert!(out["refused"].as_str().unwrap().contains("Over the tube"), "{out}");
}
