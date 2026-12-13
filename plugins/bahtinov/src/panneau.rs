//! Le panneau « Masque de Bahtinov », rangé à droite : une case par réglage chiffré du dernier
//! masque fait dans le dessin. Changer une case refait ce masque sur place (l'édition d'omicore) ;
//! sans masque, la première case changée en fait un.
//!
//! SolidCraft compare le panneau que décrit le plugin à celui du manifeste : les deux viennent de
//! [`CASES`]. Ses titres ne changent pas avec la langue (seules ses données le peuvent) : ils sont
//! écrits dans les deux langues.

use crate::langue::{Lang, LANG};
use crate::masque;
use crate::{Failure, Host, Prefs};
use omicore::edit::OP;
use omicore::schema::Ty;
use serde_json::{json, Map, Value};

/// L'identifiant du panneau, le chemin de ses données, ses deux entrées.
pub const PANEL: &str = "bahtinov";
pub const TITLE: &str = "Masque de Bahtinov / Bahtinov mask";
pub const BIND: &str = "/masque";
pub const ON_CHANGE: &str = "panneau";
pub const SHOW: &str = "afficher";
/// La case, en lecture seule, qui dit l'état du masque ou la raison d'un refus.
pub const STATE: &str = "etat";

/// Les cases du panneau : la clé française du réglage et son titre.
pub const CASES: [(&str, &str); 12] = [
    ("aperture", "Ouverture / Aperture (mm)"),
    ("focal", "Focale / Focal length (mm)"),
    ("obstruction", "Obstruction (mm)"),
    ("factor", "Facteur / Factor"),
    ("angle", "Angle (°)"),
    ("bar", "Barres / Bars (mm)"),
    ("tube_out", "Tube, extérieur / outside (mm)"),
    ("tube_in", "Tube, intérieur / inside (mm)"),
    ("clearance", "Jeu / Clearance (mm)"),
    ("rim", "Bord / Edge (mm)"),
    ("thickness", "Épaisseur / Thickness (mm)"),
    ("tabs", "Languettes / Tabs"),
];

/// Ce que le panneau demande à SolidCraft.
pub trait Ui {
    /// Remplace des données du panneau (chemin, nombre ou texte).
    fn set(&mut self, data: &[(String, Value)]);
    /// Affiche le panneau.
    fn show(&mut self);
}

/// Un panneau absent : pour l'outil en ligne de commande et les scripts, où rien ne s'affiche.
pub struct NoUi;
impl Ui for NoUi {
    fn set(&mut self, _: &[(String, Value)]) {}
    fn show(&mut self) {}
}

/// La déclaration du panneau dans le manifeste (`runtime.ui`), telle que `describe` la rend. Il
/// reste caché jusqu'au bouton « Panneau », qui le remplit avant de l'afficher.
pub fn declarations() -> Value {
    let mut fields: Vec<Value> = CASES.iter().map(|(key, label)| json!({"key": key, "label": label, "kind": "number", "choices": [], "on_change": ON_CHANGE})).collect();
    fields.push(json!({"key": STATE, "label": "Masque / Mask", "kind": "text", "choices": [], "on_change": null}));
    json!({
        "ui_version": 1,
        "panels": [{
            "id": PANEL,
            "title": TITLE,
            "zones": ["right"],
            "initially_visible": false,
            "layout": {"root": 0, "nodes": [{"widget": {"form": {"bind": BIND, "fields": fields}}}]}
        }],
        "workspaces": []
    })
}

/// Les deux entrées du panneau, pour le manifeste : celle qui l'affiche (au ruban, sans fenêtre
/// de réglages), et celle qu'appelle une case changée (hors des menus).
pub fn entries() -> [Value; 2] {
    [
        json!({
            "name": SHOW, "effect": "read",
            "slots": [{"kind": "menu", "name": "Panneau du masque / Mask panel"}, {"kind": "ribbon", "name": "Panneau / Panel"}],
            "input_schema": {"type": "object", "x-solidcraft-icon": "icons/panneau.svg", "x-solidcraft-dialog": false, "properties": {}}
        }),
        json!({"name": ON_CHANGE, "effect": "edit", "input_schema": {"type": "object", "additionalProperties": true, "properties": {}}}),
    ]
}

/// Le dernier masque enregistré dans le dessin : sa clé et ses réglages.
pub fn last(host: &mut dyn Host) -> Result<Option<(String, Value)>, Failure> {
    const PIECE: u32 = 1 << 20;
    let mut bytes = Vec::new();
    loop {
        let piece = host.read_data(bytes.len() as u64, PIECE)?;
        let full = piece.len() >= PIECE as usize;
        bytes.extend(piece);
        if !full || bytes.len() > 16 << 20 {
            break;
        }
    }
    let document: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    let records = document.get("records").and_then(Value::as_object).cloned().unwrap_or_default();
    Ok(records
        .into_iter()
        .filter(|(_, r)| r.get("entry").and_then(Value::as_str) == Some("masque"))
        .filter_map(|(k, r)| Some((k.parse::<u64>().ok()?, k, r.get("params").cloned().unwrap_or(json!({})))))
        .max_by_key(|(n, _, _)| *n)
        .map(|(_, k, p)| (k, p)))
}

/// La valeur d'un réglage dans les réglages d'un masque, ou sa valeur par défaut.
fn value_of(params: &Value, l: Lang, key: &'static str) -> Value {
    if let Some(v) = params.get(l.k(key)).filter(|v| !v.is_null()) {
        return v.clone();
    }
    match masque::fields(Lang::Fr).into_iter().find(|f| f.key == key).map(|f| f.ty) {
        Some(Ty::Num { default, .. }) => json!(default),
        Some(Ty::Int { default, .. }) => json!(default),
        Some(Ty::Choice { default, .. }) => json!(default),
        _ => Value::Null,
    }
}

/// Les données du panneau : les réglages du masque et son état.
fn data(params: &Value, state: &str) -> Vec<(String, Value)> {
    let l = Lang::of(params);
    let mut out: Vec<(String, Value)> = CASES.iter().map(|(key, _)| (format!("{BIND}/{key}"), value_of(params, l, key))).collect();
    out.push((format!("{BIND}/{STATE}"), json!(state)));
    out
}

/// L'état d'un masque fait : son nom, son pas et ses fentes.
fn made(out: &Value, l: Lang) -> String {
    let n = |k: &str| l.n(out[k].as_f64().unwrap_or(0.0));
    let mask = out["mask"].as_str().unwrap_or("");
    match l {
        Lang::Fr => format!("{mask} : pas de {} mm, fentes de {} mm", n("pitch_mm"), n("slot_mm")),
        Lang::En => format!("{mask}: pitch {} mm, slots {} mm", n("pitch_mm"), n("slot_mm")),
    }
}

/// Met le panneau aux réglages du dernier masque, avec l'état `state` (ou le nom du masque).
fn refresh(host: &mut dyn Host, prefs: &mut dyn Prefs, ui: &mut dyn Ui, state: Option<String>) -> Result<(), Failure> {
    match last(host)? {
        Some((_, params)) => {
            let l = Lang::of(&params);
            let state = state.unwrap_or_else(|| {
                let d = |k| Lang::En.n(value_of(&params, l, k).as_f64().unwrap_or(0.0));
                format!("{} D{} F{}", l.t("Masque de Bahtinov", "Bahtinov mask"), d("aperture"), d("focal"))
            });
            ui.set(&data(&params, &state));
        }
        None => {
            let l = Lang::named(prefs.get(LANG).as_ref().and_then(Value::as_str));
            let state = state.unwrap_or_else(|| l.t("Aucun masque : changez une case pour en faire un.", "No mask: change a box to make one.").to_owned());
            ui.set(&data(&json!({LANG: l.code()}), &state));
        }
    }
    Ok(())
}

/// Le bouton « Panneau » : remplit le panneau et l'affiche.
pub fn show(host: &mut dyn Host, prefs: &mut dyn Prefs, ui: &mut dyn Ui) -> Result<Value, Failure> {
    refresh(host, prefs, ui, None)?;
    ui.show();
    Ok(json!({"panel": PANEL}))
}

/// Après un masque fait par la fenêtre : le panneau suit ce masque.
pub fn follow(host: &mut dyn Host, prefs: &mut dyn Prefs, ui: &mut dyn Ui, out: &Value) {
    let l = Lang::of(&last(host).ok().flatten().map(|(_, p)| p).unwrap_or(Value::Null));
    let _ = refresh(host, prefs, ui, Some(made(out, l)));
}

/// Si le réglage `key` sert avec ces réglages-là ; sinon, pourquoi pas.
fn unused(key: &str, params: &Value, l: Lang) -> Option<&'static str> {
    let choice = |k: &'static str| value_of(params, l, k).as_str().map(str::to_owned).unwrap_or_default();
    let (instrument, mount) = (choice("instrument"), choice("mount"));
    match key {
        "obstruction" if instrument == "refractor" => Some(l.t("une lunette n'a pas d'obstruction centrale : changez l'instrument dans la fenêtre du masque", "a refractor has no central obstruction: change the instrument in the mask's window")),
        "tube_out" if mount != "cap" => Some(l.t("le diamètre extérieur du tube ne sert qu'avec la fixation « Coiffe le tube »", "the tube's outside diameter is used only with « Over the tube » mounting")),
        "tube_in" if mount != "plug" => Some(l.t("le diamètre intérieur du tube ne sert qu'avec la fixation « Entre dans le tube »", "the tube's inside diameter is used only with « Into the tube » mounting")),
        "clearance" if mount == "plate" => Some(l.t("le jeu ne sert pas avec une plaque seule", "the clearance is not used with a plate only")),
        "rim" if mount == "cap" => Some(l.t("la largeur du bord ne sert pas avec la fixation « Coiffe le tube »", "the edge width is not used with « Over the tube » mounting")),
        _ => None,
    }
}

/// Le nombre d'une case changée : un nombre, ou une valeur marquée de son type.
fn number(value: &Value) -> Option<f64> {
    value.as_f64().or_else(|| value.as_object()?.values().next()?.as_f64())
}

/// Une case changée : refait le dernier masque avec la nouvelle valeur, ou en fait un. Des
/// réglages refusés laissent le masque comme il était, remettent la case à sa valeur et le panneau
/// dit pourquoi.
pub fn change(host: &mut dyn Host, prefs: &mut dyn Prefs, ui: &mut dyn Ui, event: &Value) -> Result<Value, Failure> {
    let path = event.get("path").and_then(Value::as_str).unwrap_or("");
    let name = path.rsplit('/').next().unwrap_or("");
    let Some(&(key, _)) = CASES.iter().find(|(k, _)| *k == name) else {
        return Err(Failure::Input("path", format!("aucune case « {path} » / no box « {path} »")));
    };
    let Some(mut v) = event.get("value").and_then(number) else {
        return Err(Failure::Input("value", "un nombre / a number".into()));
    };
    if key == "tabs" {
        v = v.round();
    }
    let previous = last(host)?;
    let (record, params) = match &previous {
        Some((k, p)) => (Some(k.clone()), p.clone()),
        None => (None, json!({LANG: Lang::named(prefs.get(LANG).as_ref().and_then(Value::as_str)).code()})),
    };
    let l = Lang::of(&params);
    if let Some(why) = unused(key, &params, l) {
        refresh(host, prefs, ui, Some(why.to_owned()))?;
        return Ok(json!({"refused": why}));
    }
    // Les nouveaux réglages sont vérifiés avant de toucher au dessin : refait sur place, le
    // masque est retiré avant d'être reconstruit, et un refus à ce moment-là l'aurait effacé.
    let mut merged = params.as_object().cloned().unwrap_or_default();
    merged.insert(l.k(key).into(), if key == "tabs" { json!(v as u32) } else { json!(v) });
    if let Err(Failure::Input(_, why)) = masque::check(&Value::Object(merged)) {
        refresh(host, prefs, ui, Some(why.clone()))?;
        return Ok(json!({"refused": why}));
    }
    let mut inputs = Map::new();
    inputs.insert(LANG.into(), json!(l.code()));
    inputs.insert(l.k(key).into(), if key == "tabs" { json!(v as u32) } else { json!(v) });
    if let Some(k) = &record {
        inputs.insert(OP.into(), json!(k));
    }
    let mut run = crate::execute(host, prefs, &mut NoUi, "masque", &Value::Object(inputs.clone()));
    // Un masque effacé du dessin : on en fait un nouveau avec ses réglages.
    if matches!(&run, Err(Failure::Input(k, _)) if *k == OP) {
        let mut fresh = params.as_object().cloned().unwrap_or_default();
        fresh.remove(OP);
        fresh.insert(l.k(key).into(), inputs[l.k(key)].clone());
        run = crate::execute(host, prefs, &mut NoUi, "masque", &Value::Object(fresh));
    }
    match run {
        Ok(out) => {
            refresh(host, prefs, ui, Some(made(&out, l)))?;
            Ok(out)
        }
        // Après la vérification, un refus vient du dessin : l'erreur fait annuler toute la
        // modification par SolidCraft.
        Err(e) => Err(e),
    }
}
