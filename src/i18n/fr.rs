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
            Message::DuplicateId { id, first, second } => format!("{id} est défini deux fois : {first} et {second}"),
            Message::UnknownReference { id, at } => format!("{id} est cité dans {at} mais n'est défini nulle part"),
            Message::UseCaseWithoutBehavior { use_case } => format!(
                "{use_case} n'a ni diagramme de séquence ni diagramme d'activité (03-uml/sequences/ ou 03-uml/activites/)"
            ),
            Message::UseCaseWithoutScreen { use_case } => format!(
                "{use_case} n'est relié à aucun écran ECR (si c'est voulu, écris « — » dans le champ Écrans de sa fiche)"
            ),
            Message::StatusMismatch {
                name,
                format,
                at,
                missing,
                extra,
            } => {
                let mut parts = Vec::new();
                if !missing.is_empty() {
                    parts.push(format!("il manque {}", missing.join(", ")));
                }
                if !extra.is_empty() {
                    parts.push(format!("en trop : {}", extra.join(", ")));
                }
                format!(
                    "Statuts de {name} incohérents en {format} ({at}) : {}",
                    parts.join(" ; ")
                )
            }
            Message::EventNotInDomainModel { event } => {
                format!("{event} n'apparaît pas dans le modèle de domaine (context-map.cml)")
            }
            Message::ForbiddenTerm { synonym, term, at } => {
                format!("« {synonym} » est un synonyme interdit de « {term} » (glossaire) : {at}")
            }
            Message::NfrWithoutAdr { nfr } => {
                format!("{nfr} n'est couverte par aucun ADR (à citer dans la ligne « Réf. : » d'un ADR)")
            }
            Message::MatrixOutdated => {
                "La matrice de traçabilité n'est pas à jour : lance « cyanoplan trace »".to_string()
            }
            Message::UnknownCheck { check } => format!("Vérification inconnue dans cyanoplan.json : {check}"),
            Message::InvalidSeverity { check, value } => format!(
                "Sévérité invalide pour {check} dans cyanoplan.json : « {value} » (attendu : error, warning, info ou off)"
            ),
        }
    }

    fn tagline(&self) -> &'static str {
        "The Software Design Blueprint Framework"
    }

    fn help(&self) -> &'static str {
        "  Usage :
    cyanoplan init [dossier] [--name \"Nom du projet\"] [--force]
        Initialise la structure de conception dans le dossier (par défaut : dossier courant).
    cyanoplan check [dossier] [--format text|json|sarif]
        Vérifie la complétude et la traçabilité de la conception.
    cyanoplan trace [dossier] [--check]
        Régénère la matrice de traçabilité (--check : vérifie seulement qu'elle est à jour).
    cyanoplan graph [dossier] [--format mermaid|json] [--output fichier]
        Exporte le graphe de traçabilité en Mermaid ou en JSON.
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

    fn check_description(&self, check: &str) -> &'static str {
        match check {
            "required-files" => "Les fichiers obligatoires de la conception existent.",
            "template-vars" => "Aucune variable de template {{…}} ne reste dans docs/.",
            "duplicate-id" => "Chaque identifiant est défini une seule fois.",
            "unknown-reference" => "Chaque identifiant cité est défini dans sa source de vérité.",
            "rule-without-spec" => "Chaque règle RG a une spécification exécutable (Gherkin ou DMN).",
            "usecase-without-sheet" => "Chaque cas d'utilisation du diagramme a une fiche.",
            "usecase-without-behavior" => "Chaque cas d'utilisation a un diagramme de séquence ou d'activité.",
            "usecase-without-screen" => "Chaque cas d'utilisation est relié à au moins un écran.",
            "status-mismatch" => "Les statuts sont identiques en CML, UML, DBML, JSON Schema et OpenAPI.",
            "event-not-modeled" => "Chaque événement EVT figure dans le CML et dans AsyncAPI.",
            "forbidden-term" => "Les synonymes interdits du glossaire ne sont pas utilisés.",
            "enf-without-adr" => "Chaque exigence non fonctionnelle ENF est couverte par un ADR.",
            "not-in-matrix" => "Chaque règle et chaque cas d'utilisation figurent dans la matrice.",
            "matrix-outdated" => "La matrice de traçabilité est à jour (cyanoplan trace).",
            "screen-without-wireframe" => "Chaque écran ECR a un wireframe.",
            "open-questions" => "Questions ouvertes restant à résoudre.",
            "layer-status" => "Couches de conception pas encore validées.",
            "config" => "cyanoplan.json est valide.",
            _ => "",
        }
    }

    fn layer_label(&self, layer: &str) -> &'static str {
        match layer {
            "00-vision" => "00 · Vision",
            "01-domaine" => "01 · Domaine",
            "02-regles-metier" => "02 · Règles métier",
            "03-uml" => "03 · UML",
            "04-architecture" => "04 · Architecture",
            "05-donnees" => "05 · Données",
            "06-api" => "06 · API",
            "07-ux-ui" => "07 · UX/UI",
            "99-tracabilite" => "99 · Traçabilité",
            _ => "Autre",
        }
    }

    fn link_label(&self, kind: &str) -> &'static str {
        match kind {
            "specifies" => "spécifie",
            "tests" => "teste",
            "illustrates" => "illustre",
            "displays" => "affiche",
            "exposes" => "expose",
            "publishes" => "publie",
            "models" => "modélise",
            "traces" => "trace",
            _ => "référence",
        }
    }

    fn files_label(&self) -> &'static str {
        "Fichiers"
    }

    fn matrix_headers(&self) -> [&'static str; 7] {
        [
            "Exigence",
            "Cas d'utilisation",
            "Règles",
            "Entités",
            "Écrans",
            "API",
            "Tests",
        ]
    }

    fn matrix_document(&self, block: &str) -> String {
        format!(
            "# Matrice de traçabilité

> Le tableau est généré par `npx cyanoplan trace` à partir des fichiers de conception : ne le modifie pas à la main.
> `npx cyanoplan check` signale une matrice qui n'est plus à jour.

{block}

## Notes manuelles

<!-- Cette section est conservée telle quelle par `cyanoplan trace`. -->
"
        )
    }

    fn trace_written(&self, file: &str, rows: usize) -> String {
        format!("✔ Matrice de traçabilité régénérée : {file} ({rows} ligne(s))")
    }

    fn trace_unchanged(&self, file: &str) -> String {
        format!("✔ Matrice de traçabilité déjà à jour : {file}")
    }

    fn trace_outdated(&self, file: &str) -> String {
        format!("✖ La matrice de traçabilité n'est pas à jour : {file} (lance « cyanoplan trace »)")
    }

    fn trace_up_to_date(&self, file: &str) -> String {
        format!("✔ La matrice de traçabilité est à jour : {file}")
    }

    fn trace_no_docs(&self) -> String {
        "✖ Dossier docs/ introuvable : lance d'abord « cyanoplan init ».".to_string()
    }

    fn write_failed(&self, file: &str, reason: &str) -> String {
        format!("✖ Écriture impossible de {file} : {reason}")
    }

    fn graph_written(&self, file: &str, elements: usize, links: usize) -> String {
        format!("✔ Graphe exporté dans {file} ({elements} éléments, {links} liens)")
    }
}
