use phone_manager::{generate_plantuml, load_contacts, Trie};
use std::fs;
use std::path::Path;
use std::process;

fn main() {
    // --- Lecture du fichier JSON ---
    let json_path = Path::new("data/contacts.json");
    let json = fs::read_to_string(json_path).unwrap_or_else(|e| {
        eprintln!("Erreur : impossible de lire '{}' : {}", json_path.display(), e);
        process::exit(1);
    });

    // --- Désérialisation ---
    let contacts = load_contacts(&json).unwrap_or_else(|e| {
        eprintln!("Erreur : JSON invalide : {}", e);
        process::exit(1);
    });

    println!("✅ {} contact(s) chargé(s) depuis {}", contacts.len(), json_path.display());

    // --- Construction du Trie ---
    let mut trie = Trie::new();
    for contact in contacts {
        println!("  + Insertion : {} ({})", contact.name, contact.phone);
        trie.insert(contact);
    }
    println!("✅ Trie construit.\n");

    // --- Démonstration : recherche exacte ---
    let test_number = "0612345678";
    match trie.search(test_number) {
        Some(c) => println!("🔍 Recherche '{}' → trouvé : {}", test_number, c.name),
        None => println!("🔍 Recherche '{}' → non trouvé", test_number),
    }

    // --- Démonstration : autocomplétion par préfixe ---
    let prefix = "0612";
    let results = trie.starts_with(prefix);
    println!(
        "\n📋 Contacts commençant par '{}' ({} résultat(s)) :",
        prefix,
        results.len()
    );
    for c in &results {
        println!("  - {} : {}", c.name, c.phone);
    }

    // --- Génération du fichier PlantUML ---
    fs::create_dir_all("graph").unwrap_or_else(|e| {
        eprintln!("Erreur : impossible de créer le dossier 'graph' : {}", e);
        process::exit(1);
    });

    let puml_content = generate_plantuml(&trie);
    let puml_path = "graph/trie.puml";
    fs::write(puml_path, &puml_content).unwrap_or_else(|e| {
        eprintln!("Erreur : impossible d'écrire '{}' : {}", puml_path, e);
        process::exit(1);
    });

    println!("\n✅ Fichier PlantUML généré : {}", puml_path);
    println!("   → Ouvrez http://localhost:8080/ et collez le contenu pour visualiser.");
}
