# Gestionnaire de numéros de téléphone — Trie en Rust

## Description

Ce projet implémente un **trie (prefix tree)** en Rust pour stocker et accéder efficacement à des numéros de téléphone.

Le programme :
1. Lit un fichier JSON contenant des contacts (`data/contacts.json`)
2. Construit un trie en mémoire
3. Génère un fichier PlantUML MindMap (`graph/trie.puml`) pour visualiser la structure

## Structure du projet

```
phone-manager/
├── Cargo.toml
├── README.md
├── data/
│   └── contacts.json       ← données de test (ne pas modifier)
├── graph/
│   └── trie.puml           ← généré à l'exécution
└── src/
    ├── lib.rs              ← Trie, Contact, génération PlantUML, tests
    └── main.rs             ← point d'entrée
```

## Lancement

```bash
cargo run --release
```

## Tests

```bash
cargo test
```

## Visualiser le graphe PlantUML

1. Installer [Docker](https://docs.docker.com/desktop/)
2. Lancer le serveur PlantUML :
   ```bash
   docker pull plantuml/plantuml-server:jetty
   docker run -d -p 8080:8080 plantuml/plantuml-server:jetty
   ```
3. Ouvrir [http://localhost:8080/](http://localhost:8080/)
4. Copier-coller le contenu de `graph/trie.puml`

## Dépendances

- `serde` + `serde_json` : désérialisation JSON
- Trie : implémenté **from scratch** (aucun crate externe)

## Contraintes respectées

- `#![forbid(unsafe_code)]` présent dans `lib.rs`
- Pas de crate externe pour le Trie
- Données de test inchangées dans `data/`
- Fichiers PlantUML dans `graph/`
