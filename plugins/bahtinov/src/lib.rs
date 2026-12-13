//! Masque de Bahtinov / Bahtinov mask, un plugin SolidCraft : un masque de mise au point pour
//! lunette ou télescope, à imprimer, qui coiffe le tube, entre dedans ou reste une plaque seule.
//!
//! La fenêtre est en français ou en anglais, au choix en haut ([`langue`]) ; le plugin retient la
//! dernière langue employée dans le réglage par utilisateur de SolidCraft (`user-storage@0.1`).
//! Un masque se modifie après coup (« Modifier un masque ») : sa fenêtre se rouvre avec ses
//! réglages, et le masque change sur place (l'édition d'omicore). Le panneau du masque, rangé à
//! droite, refait le dernier masque à chaque case changée ([`panneau`]).

pub mod grille;
pub mod langue;
pub mod masque;
pub mod panneau;

use langue::{Lang, LANG};
use panneau::Ui;
pub use omicore::{Failure, Host};
use omicore::edit::Edit;
use serde_json::{json, Value};

/// Les commandes SolidCraft que le plugin appelle, celles de l'édition comprises : la liste
/// `runtime.commands` du manifeste, triée. SolidCraft refuse toutes les autres.
pub const COMMANDS: [&str; 24] = [
    "body.rename",
    "browser.visibility",
    "component.activate",
    "component.create",
    "component.delete",
    "component.list",
    "component.rename",
    "document.inspect",
    "joint.delete",
    "joint.drive",
    "joint.list",
    "model.faces",
    "occurrence.move",
    "plugin.preview",
    "sketch.redefine",
    "sketch.replace",
    "solid.extrude",
    "storage.patch",
    "timeline.add",
    "timeline.delete",
    "timeline.redefine",
    "timeline.rename",
    "timeline.roll_to",
    "timeline.roll_to_end",
];

/// Les commandes de la construction elle-même.
pub const OWN: [&str; 9] = ["browser.visibility", "component.activate", "component.create", "component.list", "document.inspect", "occurrence.move", "plugin.preview", "solid.extrude", "timeline.add"];

pub const META: omicore::manifest::Meta = omicore::manifest::Meta {
    id: "bahtinov",
    name: "Masque de Bahtinov / Bahtinov mask",
    version: env!("CARGO_PKG_VERSION"),
    description: "Masque de Bahtinov à imprimer pour lunette ou télescope, qui coiffe le tube ou entre dedans. / Printable Bahtinov focusing mask for refractors and telescopes, over or into the tube.",
    min_host_version: "0.51.0",
    updates: "",
    group_icon,
};

fn group_icon(_: &str) -> &'static str {
    "icons/masque.svg"
}

/// L'adresse du mode d'emploi, et sa partie sur la modification d'un masque.
pub const README: &str = "https://github.com/PatrickBerger89/solidcraft-bahtinov";

fn forms() -> Vec<omicore::schema::Entry> {
    vec![masque::entry()]
}

fn run(host: &mut dyn Host, entry: &str, params: &Value) -> Result<Value, Failure> {
    match entry {
        "masque" => masque::build(host, params),
        _ => Err(Failure::Input("entry", "entrée inconnue / unknown entry".into())),
    }
}

/// Les masques restent modifiables : l'entrée `edit` rouvre la fenêtre d'un masque choisi.
pub const EDIT: Edit = Edit::new(&META, &["masque"], forms, run).naming(
    "mask",
    "Modifier un masque / Edit a mask",
    "mask",
    "Masque / Mask",
    "Le masque à changer : choisissez-le ou l'une de ses faces, sa fenêtre s'ouvre avec ses réglages. / The mask to change: pick it or one of its faces, and its window opens with its settings.",
    "modifier-un-masque",
);

/// Les réglages que le plugin garde pour l'utilisateur, hors des dessins : la langue.
pub trait Prefs {
    fn get(&mut self, key: &str) -> Option<Value>;
    fn set(&mut self, key: &str, value: Value);
}

/// Le `plugin.json` du plugin : sans dépôt de mises à jour, avec le réglage par utilisateur, le
/// lien de l'entrée `edit` vers ce mode d'emploi, et le panneau avec ses deux entrées.
pub fn plugin_json() -> String {
    let text = EDIT.manifest(&OWN, true);
    let text = text.replace(&format!("https://github.com/omigamedev/{}#", META.id), &format!("{README}#"));
    let mut json: Value = serde_json::from_str(&text).expect("manifeste JSON");
    if let Some(map) = json.as_object_mut() {
        map.shift_remove("updates");
        if let Some(caps) = map.get_mut("capabilities").and_then(Value::as_array_mut) {
            caps.push(Value::from("user-storage@0.1"));
            caps.push(Value::from("ui@0.1"));
        }
        if let Some(runtime) = map.get_mut("runtime").and_then(Value::as_object_mut) {
            if let Some(entries) = runtime.get_mut("entries").and_then(Value::as_array_mut) {
                entries.extend(panneau::entries());
            }
            if let Some(groups) = runtime.get_mut("ribbon_groups").and_then(Value::as_array_mut) {
                if let Some(entries) = groups.first_mut().and_then(|g| g.get_mut("entries")).and_then(Value::as_array_mut) {
                    entries.push(Value::from(panneau::SHOW));
                }
            }
            runtime.insert("ui".into(), panneau::declarations());
        }
    }
    serde_json::to_string_pretty(&json).expect("manifeste JSON") + "\n"
}

/// Lance l'entrée `entry`. Un nouveau masque retient la langue de sa fenêtre, et le panneau suit
/// le masque fait.
pub fn execute(host: &mut dyn Host, prefs: &mut dyn Prefs, ui: &mut dyn Ui, entry: &str, params: &Value) -> Result<Value, Failure> {
    match entry {
        panneau::SHOW => return panneau::show(host, prefs, ui),
        panneau::ON_CHANGE => return panneau::change(host, prefs, ui, params),
        _ => {}
    }
    if entry == "masque" && params.get(LANG).is_some() {
        prefs.set(LANG, json!(Lang::of(params).code()));
    }
    // L'édition contrôle les bornes avant la construction : son refus, en anglais, est dit dans
    // la langue de la fenêtre.
    let l = Lang::of(params);
    let out = EDIT.execute(host, entry, params).map_err(|e| match e {
        Failure::Input(key, why) => Failure::Input(key, l.bounds(&why)),
        other => other,
    })?;
    if entry == "masque" {
        panneau::follow(host, prefs, ui, &out);
    }
    Ok(out)
}

fn inner_hook(_: &mut dyn Host, entry: &str, values: &Value) -> Result<Value, Failure> {
    Ok(match entry {
        "masque" => masque::hook(values),
        _ => json!({}),
    })
}

/// La réponse au dialogue pour l'entrée `entry` : la langue s'ouvre sur la dernière employée,
/// sauf pour un masque qu'on modifie, qui garde la sienne.
pub fn update_fields(host: &mut dyn Host, prefs: &mut dyn Prefs, entry: &str, values: &Value) -> Result<Value, Failure> {
    let mut out = EDIT.hook(host, entry, values, inner_hook)?;
    if entry == "masque" {
        if let Some(map) = out.as_object_mut() {
            if !map.contains_key(LANG) {
                let remembered = Lang::named(prefs.get(LANG).as_ref().and_then(Value::as_str));
                map.insert(LANG.into(), json!({"default": remembered.code()}));
            }
        }
    }
    Ok(out)
}

/// Le composant WebAssembly (monde `command-dialog-plugin`), sur le modèle de la macro
/// `command_plugin!` d'omicore (licence MIT), avec en plus le réglage par utilisateur.
#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ world: "panel-dialog-plugin", path: "../../wit" });

    use craft::plugin::types::{CommandFailure, Datum, FieldFailure, PluginError, Value as Cell};
    use craft::plugin::ui::{self, Declarations, DockZone, Field, FieldKind, FormSpec, Layout, Node, PanelSpec, UiEvent, Widget};
    use craft::plugin::{commands, control, forms, log, storage, user_storage};
    use crate::panneau;
    use omicore::{Failure, Host};
    use serde_json::Value;

    struct Wasm;
    impl Host for Wasm {
        fn run(&mut self, command: &str, args: Value) -> Result<Value, Failure> {
            match commands::run(command, &args.to_string()) {
                Ok(_) if omicore::UNREAD.contains(&command) => Ok(Value::Null),
                Ok(text) => Ok(serde_json::from_str(&text).unwrap_or(Value::Null)),
                Err(e) => Err(Failure::Command(command.to_string(), format!("{e:?}"))),
            }
        }
        fn progress(&mut self, fraction: f32, message: &str) {
            control::progress(fraction, message);
        }
        fn cancelled(&mut self) -> bool {
            control::cancelled()
        }
        fn open_form(&mut self, entry: &str, params: &Value) -> Result<(), Failure> {
            forms::open(entry, &params.to_string()).map_err(|e| Failure::Command("forms.open".into(), format!("{e:?}")))
        }
        fn log(&mut self, level: omicore::Level, message: &str) {
            let level = match level {
                omicore::Level::Info => log::Level::Info,
                omicore::Level::Warn => log::Level::Warn,
                omicore::Level::Error => log::Level::Error,
            };
            log::log(level, message);
        }
        fn read_data(&mut self, offset: u64, len: u32) -> Result<Vec<u8>, Failure> {
            storage::get_document(None, offset, len).map_err(|e| Failure::Command("storage.get-document".into(), format!("{e:?}")))
        }
    }

    /// Le réglage par utilisateur : une erreur de lecture ou d'écriture laisse la langue par
    /// défaut, sans empêcher de construire.
    struct User;
    impl crate::Prefs for User {
        fn get(&mut self, key: &str) -> Option<Value> {
            user_storage::get(key).ok().flatten().and_then(|text| serde_json::from_str(&text).ok())
        }
        fn set(&mut self, key: &str, value: Value) {
            let _ = user_storage::set(key, &value.to_string());
        }
    }

    /// Le panneau du masque : une erreur de SolidCraft en le remplissant n'empêche rien.
    struct Panel;
    impl crate::Ui for Panel {
        fn set(&mut self, data: &[(String, Value)]) {
            let data: Vec<Datum> = data
                .iter()
                .map(|(path, v)| Datum {
                    path: path.clone(),
                    value: match v {
                        Value::Number(n) => Cell::Number(n.as_f64().unwrap_or(0.0)),
                        Value::String(s) => Cell::Text(s.clone()),
                        _ => Cell::None,
                    },
                })
                .collect();
            let _ = ui::set_data(panneau::PANEL, &data);
        }
        fn show(&mut self) {
            let _ = ui::show_panel(panneau::PANEL, true);
        }
    }

    fn parse(field: &str, text: &str) -> Result<Value, PluginError> {
        serde_json::from_str(text).map_err(|e| PluginError::InvalidInput(FieldFailure { field: field.into(), reason: e.to_string() }))
    }

    fn reply(result: Result<Value, Failure>) -> Result<String, PluginError> {
        match result {
            Ok(v) => Ok(v.to_string()),
            Err(Failure::Input(field, reason)) => Err(PluginError::InvalidInput(FieldFailure { field: field.into(), reason })),
            Err(Failure::Command(command, reason)) => {
                log::log(log::Level::Error, &format!("{command} failed: {reason}"));
                Err(PluginError::CommandFailed(CommandFailure { command, reason }))
            }
            Err(Failure::Cancelled) => Err(PluginError::Cancelled),
            Err(Failure::Unsupported(reason)) => Err(PluginError::Unsupported(reason)),
        }
    }

    struct Plugin;
    impl exports::craft::plugin::entry::Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            let params = parse("params", &params)?;
            reply(crate::execute(&mut Wasm, &mut User, &mut Panel, &entry, &params))
        }
    }

    impl exports::craft::plugin::dialog_provider::Guest for Plugin {
        fn update_fields(entry: String, values: String) -> Result<String, PluginError> {
            let values = parse("values", &values)?;
            reply(crate::update_fields(&mut Wasm, &mut User, &entry, &values))
        }
    }

    /// Le panneau tel que le manifeste le déclare ([`panneau::declarations`]).
    impl exports::craft::plugin::ui_provider::Guest for Plugin {
        fn describe() -> Declarations {
            let field = |key: &str, label: &str, kind: FieldKind, on_change: Option<&str>| Field { key: key.into(), label: label.into(), kind, choices: vec![], on_change: on_change.map(Into::into) };
            let mut fields: Vec<Field> = panneau::CASES.iter().map(|(k, l)| field(k, l, FieldKind::Number, Some(panneau::ON_CHANGE))).collect();
            fields.push(field(panneau::STATE, "Masque / Mask", FieldKind::Text, None));
            Declarations {
                ui_version: 1,
                panels: vec![PanelSpec {
                    id: panneau::PANEL.into(),
                    title: panneau::TITLE.into(),
                    zones: vec![DockZone::Right],
                    layout: Layout { root: 0, nodes: vec![Node { widget: Widget::Form(FormSpec { bind: panneau::BIND.into(), fields }) }] },
                }],
                workspaces: vec![],
            }
        }
        fn on_event(_: UiEvent) -> Result<(), PluginError> {
            Ok(())
        }
        fn on_enter(_: String) -> Result<(), PluginError> {
            Ok(())
        }
        fn on_exit(_: String) -> Result<(), PluginError> {
            Ok(())
        }
    }

    export!(Plugin);
}

#[cfg(test)]
mod tests;
