#!/usr/bin/env node
/*
 * Cyanoplan CLI — The Software Design Blueprint Framework
 * Commandes : init, check, help, version. Aucune dépendance.
 */
'use strict';

const fs = require('fs');
const path = require('path');

const VERSION = require('../package.json').version;
const TEMPLATE_DIR = path.join(__dirname, '..', 'template');
const TEXT_EXT = new Set(['.md', '.mdc', '.json', '.yaml', '.yml', '.puml', '.cml', '.c4', '.dbml', '.feature', '.dmn', '.bpmn', '.txt']);

const c = process.stdout.isTTY
  ? { blue: s => `\x1b[34m${s}\x1b[0m`, green: s => `\x1b[32m${s}\x1b[0m`, yellow: s => `\x1b[33m${s}\x1b[0m`, red: s => `\x1b[31m${s}\x1b[0m`, dim: s => `\x1b[2m${s}\x1b[0m`, bold: s => `\x1b[1m${s}\x1b[0m` }
  : { blue: s => s, green: s => s, yellow: s => s, red: s => s, dim: s => s, bold: s => s };

function banner() {
  console.log(c.blue(c.bold('\n  ◆ Cyanoplan')) + c.dim(` v${VERSION} — The Software Design Blueprint Framework\n`));
}

function parseArgs(argv) {
  const args = { _: [] };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a.startsWith('--')) {
      const key = a.slice(2);
      const next = argv[i + 1];
      if (next !== undefined && !next.startsWith('--')) { args[key] = next; i++; } else { args[key] = true; }
    } else {
      args._.push(a);
    }
  }
  return args;
}

function slugify(s) {
  return s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '_').replace(/^_|_$/g, '') || 'projet';
}

function walk(dir, base = dir) {
  let out = [];
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) out = out.concat(walk(full, base));
    else out.push(path.relative(base, full));
  }
  return out;
}

// ─── init ────────────────────────────────────────────────────────────────────

function init(args) {
  const target = path.resolve(args._[1] || '.');
  const name = typeof args.name === 'string' ? args.name : path.basename(target);
  const force = Boolean(args.force);
  const vars = {
    PROJECT_NAME: name,
    PROJECT_SLUG: slugify(name),
    DATE: new Date().toISOString().slice(0, 10),
  };

  fs.mkdirSync(target, { recursive: true });
  const files = walk(TEMPLATE_DIR);
  let created = 0;
  const skipped = [];

  for (const rel of files) {
    const src = path.join(TEMPLATE_DIR, rel);
    const dest = path.join(target, rel);
    if (fs.existsSync(dest) && !force) { skipped.push(rel); continue; }
    fs.mkdirSync(path.dirname(dest), { recursive: true });
    if (TEXT_EXT.has(path.extname(rel))) {
      const content = fs.readFileSync(src, 'utf8').replace(/\{\{(\w+)\}\}/g, (m, k) => (k in vars ? vars[k] : m));
      fs.writeFileSync(dest, content);
    } else {
      fs.copyFileSync(src, dest);
    }
    created++;
  }

  console.log(c.green(`  ✔ ${created} fichiers de conception créés dans ${target}`));
  if (skipped.length) {
    console.log(c.yellow(`  ↷ ${skipped.length} fichiers existants conservés (utilise --force pour écraser) :`));
    skipped.forEach(f => console.log(c.dim(`      ${f}`)));
  }
  console.log(`
  Prochaines étapes :
    1. Ouvre le projet dans VS Code ou Cursor et installe les extensions recommandées.
    2. Dans Claude Code, lance ${c.bold('/cyano-vision')} avec la description de ton idée.
    3. Enchaîne /cyano-domain, /cyano-rules, /cyano-uml, /cyano-architecture,
       /cyano-data-api, /cyano-ux, puis /cyano-review.
    4. Vérifie à tout moment avec ${c.bold('npx cyanoplan check')}.

  ${c.dim("Les fichiers contiennent un exemple fil rouge (gestion de commandes) à remplacer par ton domaine.")}
`);
}

// ─── check ───────────────────────────────────────────────────────────────────

const REQUIRED = [
  'AGENTS.md',
  'cyanoplan.json',
  'docs/00-vision/vision.md',
  'docs/00-vision/personas.md',
  'docs/00-vision/glossaire.md',
  'docs/01-domaine/context-map.cml',
  'docs/01-domaine/evenements.md',
  'docs/02-regles-metier/regles.md',
  'docs/03-uml/cas-utilisation.puml',
  'docs/03-uml/classes.puml',
  'docs/04-architecture/model.c4',
  'docs/05-donnees/schema.dbml',
  'docs/06-api/openapi.yaml',
  'docs/07-ux-ui/parcours.md',
  'docs/99-tracabilite/matrice.md',
];

function readIf(file) {
  return fs.existsSync(file) ? fs.readFileSync(file, 'utf8') : '';
}

function idsDefinedInTable(text, prefix) {
  const re = new RegExp(`^\\|\\s*(${prefix}-\\d+)\\b`, 'gm');
  const ids = new Set();
  let m;
  while ((m = re.exec(text))) ids.add(m[1]);
  return ids;
}

function check(args) {
  const root = path.resolve(args._[1] || '.');
  const docs = path.join(root, 'docs');
  const errors = [];
  const warnings = [];
  const infos = [];

  // 1. Fichiers obligatoires
  for (const f of REQUIRED) {
    if (!fs.existsSync(path.join(root, f))) errors.push(`Fichier manquant : ${f}`);
  }
  if (!fs.existsSync(docs)) {
    report(errors, warnings, infos);
    return;
  }

  const allDocs = walk(docs).map(rel => ({ rel: path.join('docs', rel), text: readIf(path.join(docs, rel)) }));
  const byExt = ext => allDocs.filter(f => f.rel.endsWith(ext));

  // 2. Variables de template non remplacées
  for (const f of allDocs) {
    const m = f.text.match(/\{\{\w+\}\}/);
    if (m) errors.push(`Variable non remplacée ${m[0]} dans ${f.rel}`);
  }

  // 3. Règles de gestion
  const regles = readIf(path.join(docs, '02-regles-metier', 'regles.md'));
  const rgDefined = idsDefinedInTable(regles, 'RG');
  const features = byExt('.feature');
  const dmn = byExt('.dmn');
  const tagged = new Set();
  for (const f of features) {
    for (const m of f.text.matchAll(/@(RG-\d+)\b/g)) {
      tagged.add(m[1]);
      if (!rgDefined.has(m[1])) errors.push(`${m[1]} est testée dans ${f.rel} mais absente de regles.md`);
    }
  }
  const inDmn = new Set(dmn.flatMap(f => [...f.text.matchAll(/RG[-_](\d+)/g)].map(m => `RG-${m[1]}`)));
  const matrice = readIf(path.join(docs, '99-tracabilite', 'matrice.md'));
  for (const id of rgDefined) {
    if (!tagged.has(id) && !inDmn.has(id)) warnings.push(`${id} n'a pas de spécification exécutable (scénario Gherkin @${id} ou table DMN)`);
    if (!matrice.includes(id)) warnings.push(`${id} n'apparaît pas dans la matrice de traçabilité`);
  }

  // 4. Cas d'utilisation
  const ucDoc = readIf(path.join(docs, '03-uml', 'cas-utilisation.md'));
  const ucDiagram = readIf(path.join(docs, '03-uml', 'cas-utilisation.puml'));
  const ucIds = new Set([...ucDiagram.matchAll(/\b(UC-\d+)\b/g)].map(m => m[1]));
  for (const id of ucIds) {
    if (!new RegExp(`^##\\s+${id}\\b`, 'm').test(ucDoc)) warnings.push(`${id} est dans le diagramme mais n'a pas de fiche dans cas-utilisation.md`);
    if (!matrice.includes(id)) warnings.push(`${id} n'apparaît pas dans la matrice de traçabilité`);
  }

  // 5. Événements métier ↔ AsyncAPI
  const evtIds = idsDefinedInTable(readIf(path.join(docs, '01-domaine', 'evenements.md')), 'EVT');
  const asyncapi = readIf(path.join(docs, '06-api', 'asyncapi.yaml'));
  if (asyncapi) {
    for (const id of evtIds) if (!asyncapi.includes(id)) warnings.push(`${id} n'a pas de message dans asyncapi.yaml`);
  }

  // 6. Écrans ↔ wireframes
  const parcours = readIf(path.join(docs, '07-ux-ui', 'parcours.md'));
  const ecrIds = idsDefinedInTable(parcours, 'ECR');
  const wireframes = walk(path.join(docs, '07-ux-ui')).join('\n');
  const missingWf = [...ecrIds].filter(id => !wireframes.includes(id));
  if (missingWf.length) infos.push(`Écrans sans wireframe : ${missingWf.join(', ')}`);

  // 7. Questions ouvertes
  const open = allDocs.reduce((n, f) => n + (f.text.match(/^- \[ \] \S/gm) || []).length, 0);
  if (open) infos.push(`${open} question(s) ouverte(s) à résoudre`);

  // 8. Statut des couches
  try {
    const cfg = JSON.parse(readIf(path.join(root, 'cyanoplan.json')) || '{}');
    const layers = cfg.layers || {};
    const notValidated = Object.entries(layers).filter(([, s]) => s !== 'validated').map(([k, s]) => `${k} (${s})`);
    if (notValidated.length) infos.push(`Couches non validées : ${notValidated.join(', ')}`);
  } catch (e) {
    errors.push(`cyanoplan.json invalide : ${e.message}`);
  }

  console.log(c.dim(`  ${rgDefined.size} règles · ${ucIds.size} cas d'utilisation · ${evtIds.size} événements · ${ecrIds.size} écrans\n`));
  report(errors, warnings, infos);
}

function report(errors, warnings, infos) {
  errors.forEach(e => console.log(c.red(`  ✖ ${e}`)));
  warnings.forEach(w => console.log(c.yellow(`  ⚠ ${w}`)));
  infos.forEach(i => console.log(c.blue(`  ℹ ${i}`)));
  console.log('');
  if (errors.length) {
    console.log(c.red(c.bold(`  ${errors.length} erreur(s), ${warnings.length} avertissement(s) — conception incomplète.\n`)));
    process.exitCode = 1;
  } else if (warnings.length) {
    console.log(c.yellow(c.bold(`  0 erreur, ${warnings.length} avertissement(s) — à corriger avant l'implémentation.\n`)));
  } else {
    console.log(c.green(c.bold('  ✔ Conception cohérente et traçable.\n')));
  }
}

// ─── main ────────────────────────────────────────────────────────────────────

function help() {
  console.log(`  Usage :
    cyanoplan init [dossier] [--name "Nom du projet"] [--force]
        Initialise la structure de conception dans le dossier (par défaut : dossier courant).
    cyanoplan check [dossier]
        Vérifie la complétude et la traçabilité de la conception.
    cyanoplan help | version
`);
}

const args = parseArgs(process.argv.slice(2));
const cmd = args._[0] || 'help';
banner();
switch (cmd) {
  case 'init': init(args); break;
  case 'check': check(args); break;
  case 'version': case '--version': case '-v': break;
  case 'help': case '--help': case '-h': help(); break;
  default:
    console.log(c.red(`  Commande inconnue : ${cmd}\n`));
    help();
    process.exitCode = 1;
}
