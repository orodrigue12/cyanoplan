//! French catalogue (default language).

use super::{Catalog, Message, program};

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
                format!(
                    "La matrice de traçabilité n'est pas à jour : lance « {} trace »",
                    program()
                )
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
    cyanoplan guard [dossier] [--since REF] [--install-hook [--force]]
        Garde avant le code : échoue si la conception a des erreurs, si la matrice n'est pas à jour
        ou si une couche validée a changé depuis REF ; --install-hook l'installe en hook git pre-commit.
    cyanoplan mcp [dossier]
        Serveur MCP (stdio) qui donne aux agents IA l'accès à la conception.
    cyanoplan lsp
        Serveur de langage (LSP) pour les éditeurs : problèmes, survol, définition, citations.
    cyanoplan help | version
    Raccourci : cyano (cyano check, cyano serve…).
"
    }

    fn command_help(&self, command: &str) -> Option<&'static str> {
        COMMAND_HELP
            .iter()
            .find(|(name, _)| *name == command)
            .map(|(_, text)| *text)
    }

    fn help_more(&self) -> &'static str {
        "  Aide détaillée d'une commande : cyanoplan <commande> --help (ou cyanoplan help <commande>).\n"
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
            "Complète {id} (les « — » et « à compléter »), relie-le aux autres éléments, puis lance « {p} trace » et « {p} check ».",
            p = program()
        )
    }

    fn status_profile(&self, profile: &str) -> String {
        format!("Profil : {profile}")
    }

    fn status_headers(&self) -> [&'static str; 5] {
        ["Couche", "Statut", "Éléments", "Erreurs", "Avert."]
    }

    fn status_global(&self, errors: usize, warnings: usize) -> String {
        format!(
            "Hors couches : {errors} erreur(s), {warnings} avertissement(s) (voir « {p} check »)",
            p = program()
        )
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
        format!(
            "Prochaine couche à valider : {layer} ({p} validate {layer})",
            p = program()
        )
    }

    fn status_all_validated(&self) -> String {
        "✔ Toutes les couches sont validées.".to_string()
    }

    fn validate_error(&self, error: &crate::status::ValidateError) -> String {
        use crate::status::ValidateError as E;
        match error {
            E::NoConfig => format!("cyanoplan.json est absent : lance d'abord « {} init »", program()),
            E::InvalidConfig(e) => format!("cyanoplan.json invalide : {e}"),
            E::UnknownLayer { input, layers } => {
                format!("Couche inconnue : {input}. Couches du projet : {}", layers.join(", "))
            }
            E::UnknownStatus(s) => format!("Statut inconnu : {s} (draft, review ou validated)"),
            E::Errors { layer, errors } => {
                format!(
                    "✖ {layer} ne peut pas être validée : {errors} erreur(s) à corriger (voir « {p} check »)",
                    p = program()
                )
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
        if from == Some(to) {
            return format!("✔ {layer} est déjà au statut {to} (cyanoplan.json inchangé)");
        }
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

    fn mcp(&self) -> &'static super::McpText {
        &MCP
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

    fn guard_errors(&self, errors: usize) -> String {
        format!(
            "✖ La conception a {errors} erreur(s) (voir « {p} check »)",
            p = program()
        )
    }

    fn guard_drift(&self, file: &str, layer: &str) -> String {
        format!(
            "✖ {file} a changé alors que la couche {layer} est validée : annule la modification ou repasse la couche en revue ({p} validate {layer} --to review)",
            p = program()
        )
    }

    fn guard_passed(&self, warnings: usize, since: Option<&str>) -> String {
        let drift = since.map_or(String::new(), |s| {
            format!(", aucune couche validée modifiée depuis {s}")
        });
        let warn = if warnings > 0 {
            format!(" ({warnings} avertissement(s) restant(s))")
        } else {
            String::new()
        };
        format!("✔ Garde passée : conception sans erreur, matrice à jour{drift}{warn}.")
    }

    fn guard_failed(&self) -> String {
        "Garde refusée : mets la conception en ordre avant de coder.".to_string()
    }

    fn guard_git_failed(&self, reason: &str) -> String {
        format!("✖ Impossible de lire les modifications avec git : {reason}")
    }

    fn hook_installed(&self, path: &str) -> String {
        format!("✔ Hook pre-commit installé : {path} (la garde s'exécute avant chaque commit)")
    }

    fn hook_exists(&self, path: &str) -> String {
        format!(
            "✖ Un autre hook pre-commit existe déjà : {path} (--force pour le remplacer, ou appelle « cyanoplan guard --since HEAD » depuis ce hook)"
        )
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
        format!(
            "✖ La matrice de traçabilité n'est pas à jour : {file} (lance « {p} trace »)",
            p = program()
        )
    }

    fn trace_up_to_date(&self, file: &str) -> String {
        format!("✔ La matrice de traçabilité est à jour : {file}")
    }

    fn trace_no_docs(&self) -> String {
        format!("✖ Dossier docs/ introuvable : lance d'abord « {} init ».", program())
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

static MCP: super::McpText = super::McpText {
    instructions: "Conception logicielle Cyanoplan du projet (dossier docs/), écrite en français. \
Chaque élément a un identifiant (OBJ, PER, EXI, ENF, RG, UC, ENT, EVT, ECR, ADR) défini dans un seul fichier, sa source de vérité. \
Avant de coder ou de modifier la conception, lis les éléments concernés avec get_element ou search. \
Pour créer un élément, utilise add : il choisit l'identifiant libre suivant. \
Après chaque modification de docs/, lance trace puis check, et corrige les erreurs. \
Ne valide jamais une couche : c'est une décision humaine (commande « cyanoplan validate »).",
    check: "Vérifie la complétude et la traçabilité de la conception. Renvoie les constats (erreurs, avertissements, informations) avec leur fichier et leur ligne.",
    status: "Avancement de chaque couche de conception (statut, éléments, erreurs, avertissements), couverture et prochaine couche à valider.",
    get_element: "Un élément de la conception par son identifiant (RG-001, UC-002…) : type, titre, fichier et ligne de définition, liens sortants et entrants.",
    search: "Cherche des éléments dont l'identifiant ou le titre contient le texte donné (sans tenir compte des accents ni de la casse).",
    neighbourhood: "Voisinage d'un élément dans le graphe de traçabilité : éléments reliés jusqu'à la profondeur donnée, et liens entre eux.",
    trace: "Régénère la matrice de traçabilité (docs/99-tracabilite/matrice.md). Avec check_only, indique seulement si elle est à jour.",
    add: "Ajoute un élément dans sa source de vérité avec l'identifiant libre suivant. Seuls l'identifiant et le titre sont remplis : complète ensuite le reste. Avec dry_run, montre l'ajout sans écrire.",
    id: "Identifiant de l'élément, par exemple RG-001.",
    query: "Texte cherché dans les identifiants et les titres.",
    kind: "Type d'élément à garder : obj, per, exi, enf, rg, uc, ent, evt, ecr ou adr.",
    limit: "Nombre maximal de résultats (50 par défaut).",
    depth: "Profondeur du voisinage, de 1 à 3 (1 par défaut).",
    check_only: "Vérifier seulement, sans écrire (false par défaut).",
    add_type: "Type d'élément : obj, per, exi, enf, rg, uc, ent, evt, ecr ou adr.",
    title: "Titre de l'élément.",
    dry_run: "Montrer l'ajout sans écrire (false par défaut).",
    unknown_element: "Élément inconnu",
    no_docs: "Dossier docs/ introuvable : ce dossier n'est pas un projet Cyanoplan (lance « cyanoplan init »).",
    resource: "Fichier de conception",
};

/// Detailed help of each command. `cyanoplan ` is replaced by the name the
/// user typed (`cyano `).
static COMMAND_HELP: [(&str, &str); 12] = [
    (
        "init",
        "  cyanoplan init [dossier] [--name \"Nom\"] [--profile PROFIL] [--force] [--yes]

  Crée la structure de conception dans le dossier (par défaut : le dossier courant) :
  docs/, cyanoplan.json, instructions des agents (AGENTS.md, CLAUDE.md, .cursor/, .claude/)
  et serveurs MCP. Les fichiers déjà présents sont conservés.

  Options :
    --name \"Nom\"        Nom du projet, repris dans les fichiers.
    --profile PROFIL    web (défaut), mobile, api, saas ou entreprise.
    --force             Remplace les fichiers déjà présents.
    -y, --yes           Ne pose aucune question : valeurs par défaut.

  Sans --name ni --profile, dans un terminal, les questions sont posées une à une.

  Codes de sortie : 0 si la structure est créée, 1 sinon.

  Exemples :
    cyanoplan init mon-projet --name \"Mon Projet\" --profile api
    cyanoplan init . --yes
",
    ),
    (
        "check",
        "  cyanoplan check [dossier] [--format text|json|sarif]

  Vérifie la complétude et la traçabilité de la conception : fichiers requis, identifiants
  en double ou inconnus, règles sans scénario, cas d'utilisation sans comportement ni écran,
  termes interdits du glossaire, exigences sans ADR, matrice à jour…
  Le niveau de chaque vérification se règle dans cyanoplan.json (\"checks\").

  Options :
    --format text       Rapport lisible (défaut).
    --format json       Rapport JSON, pour les scripts.
    --format sarif      Rapport SARIF 2.1.0, pour GitHub code scanning.

  Codes de sortie : 0 sans erreur (les avertissements n'échouent pas), 1 s'il reste une erreur.

  Exemples :
    cyanoplan check
    cyanoplan check ../mon-projet --format json
",
    ),
    (
        "trace",
        "  cyanoplan trace [dossier] [--check]

  Régénère le tableau de docs/99-tracabilite/matrice.md à partir des fiches de cas
  d'utilisation, des scénarios Gherkin et des opérations OpenAPI. Seul le bloc entre les
  marqueurs cyanoplan:matrice est réécrit : les notes autour sont conservées.

  Options :
    --check             N'écrit rien : vérifie seulement que la matrice est à jour.

  Codes de sortie : 0 si la matrice est écrite ou à jour, 1 si elle ne l'est pas (--check)
  ou si l'écriture échoue.

  Exemples :
    cyanoplan trace
    cyanoplan trace --check
",
    ),
    (
        "graph",
        "  cyanoplan graph [dossier] [--format mermaid|json] [-o fichier]

  Exporte le graphe de traçabilité : chaque élément et les liens entre eux.

  Options :
    --format mermaid    Diagramme Mermaid (défaut).
    --format json       Nœuds et liens en JSON.
    -o, --output F      Écrit dans le fichier F au lieu de la sortie standard.

  Codes de sortie : 0 si le graphe est exporté, 1 sinon.

  Exemples :
    cyanoplan graph > graphe.mmd
    cyanoplan graph --format json -o graphe.json
",
    ),
    (
        "export",
        "  cyanoplan export [dossier] [-o dossier-du-site] [--pdf[=fichier]] [--plantuml-server URL]

  Génère le site statique de la conception, lisible hors ligne (ouvre index.html) :
  avancement, une page par fichier et par élément, graphe, vérifications, recherche.
  Les diagrammes Mermaid sont dessinés sans réseau ; PlantUML l'est si plantuml est
  installé (plantuml dans le PATH, CYANOPLAN_PLANTUML ou PLANTUML_JAR).

  Options :
    -o, --output D          Dossier du site (défaut : site/ dans le projet).
    --pdf[=F]               Écrit aussi conception.html (toute la conception, imprimable) et
                            la convertit en PDF avec Chrome, Chromium ou Edge
                            (CYANOPLAN_BROWSER pour en choisir un).
    --plantuml-server URL   Dessine PlantUML avec ce serveur (le texte des diagrammes lui est envoyé).

  Codes de sortie : 0 si le site (et le PDF demandé) est écrit, 1 sinon.

  Exemples :
    cyanoplan export
    cyanoplan export --pdf=conception.pdf
",
    ),
    (
        "serve",
        "  cyanoplan serve [dossier] [-p port] [--open] [--plantuml-server URL]

  Sert le site de la conception sur 127.0.0.1 et recharge la page à chaque modification
  de docs/ ou de cyanoplan.json. Ctrl+C pour arrêter.

  Options :
    -p, --port N            Port (4000 par défaut ; 0 : un port libre).
    --open                  Ouvre le navigateur.
    --plantuml-server URL   Dessine PlantUML avec ce serveur.

  Codes de sortie : 1 si le serveur ne peut pas démarrer.

  Exemples :
    cyanoplan serve --open
    cyanoplan serve ../mon-projet -p 8080
",
    ),
    (
        "add",
        "  cyanoplan add <type> \"Titre\" [dossier] [--dry-run]

  Ajoute un élément dans sa source de vérité avec l'identifiant libre suivant. Un identifiant
  déjà cité, même supprimé, n'est jamais réutilisé. Seuls l'identifiant et le titre sont
  remplis : complète le reste, puis lance trace et check.

  Types :
    obj, exi, enf       docs/00-vision/vision.md
    per                 docs/00-vision/personas.md
    evt                 docs/01-domaine/evenements.md
    rg                  docs/02-regles-metier/regles.md
    uc                  docs/03-uml/cas-utilisation.md et cas-utilisation.puml
    ent                 docs/03-uml/classes.puml
    ecr                 docs/07-ux-ui/parcours.md
    adr                 nouveau fichier dans docs/04-architecture/adr/

  Options :
    --dry-run           Montre l'ajout sans rien écrire.

  Codes de sortie : 0 si l'élément est ajouté, 1 sinon.

  Exemples :
    cyanoplan add rg \"Une commande annulée n'est plus modifiable\"
    cyanoplan add uc \"Annuler une commande\" --dry-run
",
    ),
    (
        "status",
        "  cyanoplan status [dossier] [--format text|json]

  Affiche le statut de chaque couche (draft, review, validated), ses éléments, ses erreurs
  et avertissements, la couverture de la conception et la prochaine couche à valider.

  Options :
    --format json       Le même rapport en JSON.

  Codes de sortie : 0, ou 1 si le dossier n'est pas un projet Cyanoplan.

  Exemples :
    cyanoplan status
    cyanoplan status --format json
",
    ),
    (
        "validate",
        "  cyanoplan validate <couche> [dossier] [--to draft|review|validated] [--force]

  Change le statut d'une couche dans cyanoplan.json, dans l'ordre de conception. La couche
  se désigne par son numéro (02), son nom (regles) ou son dossier (02-regles-metier).
  Valider est une décision humaine : les agents IA ne doivent pas le faire seuls.

  Règles :
    - une couche avec des erreurs n'est jamais validée ;
    - une couche avec des avertissements ne l'est qu'avec --force ;
    - les couches précédentes doivent déjà être validées (--force pour passer outre) ;
    - --to review et --to draft changent le statut sans condition.

  Codes de sortie : 0 si le statut change, 1 sinon.

  Exemples :
    cyanoplan validate 00
    cyanoplan validate 02 --to review
",
    ),
    (
        "guard",
        "  cyanoplan guard [dossier] [--since REF] [--install-hook [--force]]

  La garde avant le code. Elle échoue si :
    - la conception a des erreurs ;
    - la matrice de traçabilité n'est pas à jour ;
    - avec --since, un fichier d'une couche validée a changé depuis la référence git REF
      sans que la couche soit repassée en revue.

  Options :
    --since REF         Référence git de comparaison (main, HEAD, un commit…).
    --install-hook      Installe la garde en hook git pre-commit (--since HEAD).
    --force             Avec --install-hook, remplace un autre hook pre-commit.

  Codes de sortie : 0 si la garde passe, 1 sinon.

  Exemples :
    cyanoplan guard --since main
    cyanoplan guard --install-hook
",
    ),
    (
        "mcp",
        "  cyanoplan mcp [dossier]

  Serveur MCP (Model Context Protocol) sur l'entrée et la sortie standard, pour les agents
  IA (Claude Code, Cursor…). Il est lancé par l'agent, pas à la main : les projets créés par
  init le déclarent dans .mcp.json et .cursor/mcp.json.

  Outils : check, status, get_element, search, neighbourhood, trace, add.
  Ressources : les fichiers de docs/ et cyanoplan.json.
  Valider une couche n'est pas un outil : c'est une décision humaine.

  Exemple de déclaration (.mcp.json) :
    { \"mcpServers\": { \"cyanoplan\": { \"command\": \"cyanoplan\", \"args\": [\"mcp\"] } } }
",
    ),
    (
        "lsp",
        "  cyanoplan lsp [--stdio]

  Serveur de langage (Language Server Protocol) sur l'entrée et la sortie standard, pour les
  éditeurs : VS Code et Cursor (extension Cyanoplan), Neovim, Zed, Helix, JetBrains…
  Il est lancé par l'éditeur, pas à la main. Il trouve le projet (dossier qui contient
  cyanoplan.json) dans les dossiers ouverts, ou au-dessus du premier fichier ouvert.

  Ce qu'il apporte :
    - les erreurs et avertissements de check, en direct, même sur un fichier non enregistré ;
    - au survol d'un identifiant : son type, son titre, sa définition et ses citations ;
    - aller à la définition (F12) et lister les citations (Maj+F12) ;
    - la complétion des identifiants après RG-, UC-, ENT-…

  Exemple (Neovim) :
    vim.lsp.start({ name = \"cyanoplan\", cmd = { \"cyanoplan\", \"lsp\" } })
",
    ),
];
