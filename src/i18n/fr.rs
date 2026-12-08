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
    cyanoplan init [dossier] [--name \"Nom du projet\"] [--profile web|mobile|api|saas|entreprise] [--force] [--yes]
        Initialise la structure de conception dans le dossier (par défaut : dossier courant).
        Sans --name ni --profile, les questions sont posées dans le terminal (--yes : valeurs par défaut).
    cyanoplan check [dossier] [--format text|json|sarif]
        Vérifie la complétude et la traçabilité de la conception.
    cyanoplan trace [dossier] [--check]
        Régénère la matrice de traçabilité (--check : vérifie seulement qu'elle est à jour).
    cyanoplan graph [dossier] [--format mermaid|json] [--output fichier]
        Exporte le graphe de traçabilité en Mermaid ou en JSON.
    cyanoplan export [dossier] [--output site] [--pdf[=fichier]] [--plantuml-server URL]
        Génère le site statique de la conception (hors ligne) et, avec --pdf, un PDF.
    cyanoplan serve [dossier] [--port 4000] [--open]
        Prévisualise le site sur 127.0.0.1, rechargé à chaque modification.
    cyanoplan add <type> \"Titre\" [dossier] [--dry-run]
        Ajoute un élément (obj, per, exi, enf, rg, uc, ent, evt, ecr, adr) avec l'identifiant libre suivant.
    cyanoplan status [dossier] [--format text|json]
        Affiche l'avancement de chaque couche et la couverture de la conception.
    cyanoplan validate <couche> [dossier] [--to draft|review|validated] [--force]
        Change le statut d'une couche ; la validation exige une couche sans erreur ni avertissement.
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

    fn init_profile(&self, id: &str, label: &str) -> String {
        format!("Profil : {label} ({id})")
    }

    fn init_cancelled(&self) -> &'static str {
        "Initialisation annulée."
    }

    fn add_error(&self, error: &crate::add::AddError) -> String {
        use crate::add::AddError;
        match error {
            AddError::UnknownType(t) => {
                format!("Type inconnu : {t}. Types possibles : obj, per, exi, enf, rg, uc, ent, evt, ecr, adr")
            }
            AddError::EmptyTitle => "Le titre ne peut pas être vide".to_string(),
            AddError::MissingFile(f) => format!("Fichier manquant : {f}"),
            AddError::NoModel { prefix, file } => {
                format!("Aucun élément {prefix} dans {file} pour servir de modèle : ajoute le premier à la main")
            }
        }
    }

    fn add_written(&self, id: &str, file: &str, created: bool, dry_run: bool) -> String {
        match (created, dry_run) {
            (true, false) => format!("✔ {id} créé : {file}"),
            (false, false) => format!("✔ {id} ajouté dans {file}"),
            (true, true) => format!("○ {id} serait créé : {file} (--dry-run, rien n'est écrit)"),
            (false, true) => format!("○ {id} serait ajouté dans {file} (--dry-run, rien n'est écrit)"),
        }
    }

    fn add_next_steps(&self, id: &str) -> String {
        format!(
            "Complète {id} (les « — » et « à compléter »), relie-le aux autres éléments, puis lance « cyanoplan trace » et « cyanoplan check »."
        )
    }

    fn status_profile(&self, profile: &str) -> String {
        format!("Profil : {profile}")
    }

    fn status_headers(&self) -> [&'static str; 5] {
        ["Couche", "Statut", "Éléments", "Erreurs", "Avert."]
    }

    fn status_global(&self, errors: usize, warnings: usize) -> String {
        format!("Hors couches : {errors} erreur(s), {warnings} avertissement(s) (voir « cyanoplan check »)")
    }

    fn coverage_title(&self) -> &'static str {
        "Couverture :"
    }

    fn coverage_rules(&self, (c, t): (usize, usize)) -> String {
        format!("règles avec spécification exécutable   {c}/{t}")
    }

    fn coverage_behavior(&self, (c, t): (usize, usize)) -> String {
        format!("cas d'utilisation avec comportement    {c}/{t}")
    }

    fn coverage_screens(&self, (c, t): (usize, usize)) -> String {
        format!("cas d'utilisation avec écran           {c}/{t}")
    }

    fn coverage_wireframes(&self, (c, t): (usize, usize)) -> String {
        format!("écrans avec wireframe                  {c}/{t}")
    }

    fn coverage_adr(&self, (c, t): (usize, usize)) -> String {
        format!("exigences non fonctionnelles avec ADR  {c}/{t}")
    }

    fn status_next(&self, layer: &str) -> String {
        format!("Prochaine couche à valider : {layer} (cyanoplan validate {layer})")
    }

    fn status_all_validated(&self) -> String {
        "✔ Toutes les couches sont validées.".to_string()
    }

    fn validate_error(&self, error: &crate::status::ValidateError) -> String {
        use crate::status::ValidateError as E;
        match error {
            E::NoConfig => "cyanoplan.json est absent : lance d'abord « cyanoplan init »".to_string(),
            E::InvalidConfig(e) => format!("cyanoplan.json invalide : {e}"),
            E::UnknownLayer { input, layers } => {
                format!("Couche inconnue : {input}. Couches du projet : {}", layers.join(", "))
            }
            E::UnknownStatus(s) => format!("Statut inconnu : {s} (draft, review ou validated)"),
            E::Errors { layer, errors } => {
                format!("✖ {layer} ne peut pas être validée : {errors} erreur(s) à corriger (voir « cyanoplan check »)")
            }
            E::Warnings { layer, warnings } => format!(
                "✖ {layer} n'est pas validée : {warnings} avertissement(s) restant(s). Corrige-les, ou relance avec --force pour les accepter"
            ),
            E::PreviousLayers { layer, pending } => format!(
                "✖ {layer} n'est pas validée : les couches précédentes doivent l'être d'abord ({}). Relance avec --force pour passer outre",
                pending.join(", ")
            ),
        }
    }

    fn validate_done(&self, layer: &str, from: Option<&str>, to: &str) -> String {
        format!("✔ {layer} : {} → {to} (cyanoplan.json mis à jour)", from.unwrap_or("—"))
    }

    fn validate_forced(&self, warnings: usize) -> String {
        format!("⚠ {warnings} avertissement(s) accepté(s) avec --force")
    }

    fn prompt_name(&self) -> &'static str {
        "Nom du projet"
    }

    fn prompt_profile(&self) -> &'static str {
        "Profil du projet"
    }

    fn prompt_confirm(&self, name: &str, profile: &str, target: &str) -> String {
        format!("Créer « {name} » (profil {profile}) dans {target} ?")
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

    fn element_type_label(&self, kind: crate::model::ElementType) -> &'static str {
        use crate::model::ElementType as T;
        match kind {
            T::Objective => "Objectif métier",
            T::Persona => "Persona",
            T::Requirement => "Exigence fonctionnelle",
            T::NonFunctional => "Exigence non fonctionnelle",
            T::Rule => "Règle de gestion",
            T::UseCase => "Cas d'utilisation",
            T::Entity => "Entité",
            T::Event => "Événement métier",
            T::Screen => "Écran",
            T::Decision => "Décision d'architecture",
        }
    }

    fn site(&self) -> &'static super::SiteText {
        &SITE
    }

    fn export_written(&self, pages: usize, dir: &str) -> String {
        format!("✔ Site généré : {pages} pages dans {dir} (ouvre index.html)")
    }

    fn export_plantuml(&self, renderer: &str) -> String {
        format!("Diagrammes PlantUML : {renderer}")
    }

    fn export_pdf_written(&self, file: &str, browser: &str) -> String {
        format!("✔ PDF généré : {file} (avec {browser})")
    }

    fn export_pdf_no_browser(&self, html: &str) -> String {
        format!(
            "⚠ Aucun Chrome, Chromium ou Edge trouvé pour produire le PDF. Ouvre {html} dans un navigateur et choisis « Imprimer → Enregistrer en PDF » (ou indique le navigateur avec CYANOPLAN_BROWSER)."
        )
    }

    fn export_pdf_failed(&self, reason: &str, html: &str) -> String {
        format!("✖ Le PDF n'a pas pu être produit ({reason}). Version imprimable : {html}")
    }

    fn serve_listening(&self, url: &str) -> String {
        format!("✔ Aperçu sur {url} — rechargé à chaque modification de docs/ (Ctrl+C pour arrêter)")
    }

    fn serve_rebuilt(&self, pages: usize) -> String {
        format!("↻ Site régénéré ({pages} pages)")
    }

    fn serve_failed(&self, reason: &str) -> String {
        format!("✖ Impossible de démarrer le serveur : {reason}")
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

static SITE: super::SiteText = super::SiteText {
    home: "Accueil",
    elements: "Éléments",
    graph: "Graphe de traçabilité",
    checks: "Vérifications",
    search: "Rechercher (RG-001, commande…)",
    no_result: "Aucun résultat",
    profile: "Profil",
    progress: "Avancement",
    coverage: "Couverture",
    layer: "Couche",
    status: "Statut",
    count: "Éléments",
    errors: "Erreurs",
    warnings: "Avertissements",
    id: "Identifiant",
    title: "Titre",
    kind: "Type",
    defined_in: "Défini dans",
    not_defined: "Cet identifiant est cité mais n'est défini nulle part.",
    links_out: "Relié à",
    links_in: "Cité par",
    cited_in: "Fichiers qui le citent",
    line: "ligne",
    source: "Source",
    diagram_not_drawn: "Diagramme non dessiné : installe PlantUML (commande plantuml, ou PLANTUML_JAR avec Java), ou relance avec --plantuml-server. Source :",
    severity: "Niveau",
    message: "Message",
    location: "Emplacement",
    no_finding: "Aucun problème : conception cohérente et traçable.",
    generated_by: "Généré par Cyanoplan",
    print_title: "Dossier de conception",
    contents: "Sommaire",
    menu: "Menu",
    neighbourhood: "Voisinage",
    graph_hint: "Tous les éléments et leurs liens. Pour suivre un élément précis, ouvre sa fiche depuis la page Éléments : elle montre son voisinage.",
};
