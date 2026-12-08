//! French catalogue (default language).

use super::{Catalog, Message};

pub struct French;

impl Catalog for French {
    fn message(&self, message: &Message) -> String {
        match message {
            Message::MissingFile { path } => format!("Fichier manquant : {path}"),
            Message::UnreplacedVariable { variable, file } => {
                format!("Variable non remplacée {variable} dans {file}")
            }
            Message::RuleTestedButUndefined { rule, file } => {
                format!("{rule} est testée dans {file} mais absente de regles.md")
            }
            Message::RuleWithoutSpecification { rule } => {
                format!("{rule} n'a pas de spécification exécutable (scénario Gherkin @{rule} ou table DMN)")
            }
            Message::NotInMatrix { id } => format!("{id} n'apparaît pas dans la matrice de traçabilité"),
            Message::UseCaseWithoutSheet { use_case } => {
                format!("{use_case} est dans le diagramme mais n'a pas de fiche dans cas-utilisation.md")
            }
            Message::EventWithoutAsyncApiMessage { event } => {
                format!("{event} n'a pas de message dans asyncapi.yaml")
            }
            Message::ScreensWithoutWireframe { screens } => {
                format!("Écrans sans wireframe : {}", screens.join(", "))
            }
            Message::OpenQuestions { count } => format!("{count} question(s) ouverte(s) à résoudre"),
            Message::LayersNotValidated { layers } => {
                let list: Vec<String> = layers
                    .iter()
                    .map(|(name, status)| format!("{name} ({status})"))
                    .collect();
                format!("Couches non validées : {}", list.join(", "))
            }
            Message::InvalidConfig { reason } => format!("cyanoplan.json invalide : {reason}"),
        }
    }

    fn tagline(&self) -> &'static str {
        "The Software Design Blueprint Framework"
    }

    fn help(&self) -> &'static str {
        "  Usage :
    cyanoplan init [dossier] [--name \"Nom du projet\"] [--force]
        Initialise la structure de conception dans le dossier (par défaut : dossier courant).
    cyanoplan check [dossier]
        Vérifie la complétude et la traçabilité de la conception.
    cyanoplan help | version
"
    }

    fn unknown_command(&self, command: &str) -> String {
        format!("Commande inconnue : {command}")
    }

    fn unexpected_argument(&self, argument: &str) -> String {
        format!("Argument inattendu : {argument}")
    }

    fn missing_value(&self, argument: &str) -> String {
        format!("Valeur manquante pour {argument}")
    }

    fn invalid_arguments(&self) -> String {
        "Arguments invalides".to_string()
    }

    fn init_created(&self, count: usize, target: &str) -> String {
        format!("✔ {count} fichiers de conception créés dans {target}")
    }

    fn init_skipped(&self, count: usize) -> String {
        format!("↷ {count} fichiers existants conservés (utilise --force pour écraser) :")
    }

    fn init_failed(&self, reason: &str) -> String {
        format!("✖ Initialisation impossible : {reason}")
    }

    fn init_next_steps(&self, bold: &dyn Fn(&str) -> String) -> String {
        format!(
            "  Prochaines étapes :
    1. Ouvre le projet dans VS Code ou Cursor et installe les extensions recommandées.
    2. Dans Claude Code, lance {} avec la description de ton idée.
    3. Enchaîne /cyano-domain, /cyano-rules, /cyano-uml, /cyano-architecture,
       /cyano-data-api, /cyano-ux, puis /cyano-review.
    4. Vérifie à tout moment avec {}.",
            bold("/cyano-vision"),
            bold("npx cyanoplan check")
        )
    }

    fn init_example_notice(&self) -> &'static str {
        "Les fichiers contiennent un exemple fil rouge (gestion de commandes) à remplacer par ton domaine."
    }

    fn stats(&self, rules: usize, use_cases: usize, events: usize, screens: usize) -> String {
        format!("{rules} règles · {use_cases} cas d'utilisation · {events} événements · {screens} écrans")
    }

    fn summary_errors(&self, errors: usize, warnings: usize) -> String {
        format!("{errors} erreur(s), {warnings} avertissement(s) — conception incomplète.")
    }

    fn summary_warnings(&self, warnings: usize) -> String {
        format!("0 erreur, {warnings} avertissement(s) — à corriger avant l'implémentation.")
    }

    fn summary_ok(&self) -> &'static str {
        "✔ Conception cohérente et traçable."
    }
}
