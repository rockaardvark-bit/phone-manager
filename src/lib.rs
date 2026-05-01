#![forbid(unsafe_code)]

use serde::Deserialize;
use std::collections::HashMap;

// ============================================================
// ÉTAPE 2 — Modèle de données JSON
// ============================================================

/// Représente un contact avec un nom et un numéro de téléphone.
/// Utilise `serde::Deserialize` pour la désérialisation depuis JSON.
#[derive(Debug, Deserialize, PartialEq)]
pub struct Contact {
    pub name: String,
    pub phone: String,
}

/// Désérialise un fichier JSON en une liste de contacts.
pub fn load_contacts(json: &str) -> Result<Vec<Contact>, serde_json::Error> {
    serde_json::from_str(json)
}

// ============================================================
// ÉTAPE 3 — Structure du Trie
// ============================================================

/// Un nœud du Trie.
/// Chaque nœud possède :
/// - `children` : les fils, indexés par le chiffre (char)
/// - `contact`  : le contact stocké si ce nœud termine un numéro
#[derive(Debug, Default)]
pub struct TrieNode {
    pub children: HashMap<char, Box<TrieNode>>,
    pub contact: Option<Contact>,
}

/// Le Trie principal (prefix tree).
#[derive(Debug, Default)]
pub struct Trie {
    pub root: TrieNode,
}

// ============================================================
// ÉTAPE 4 — Insertion dans le Trie
// ============================================================

impl Trie {
    /// Crée un nouveau Trie vide.
    pub fn new() -> Self {
        Trie {
            root: TrieNode::default(),
        }
    }

    /// Insère un contact dans le Trie en suivant les chiffres du numéro.
    /// Chaque chiffre du numéro constitue un niveau dans l'arbre.
    pub fn insert(&mut self, contact: Contact) {
        let mut current = &mut self.root;
        for ch in contact.phone.chars() {
            current = current
                .children
                .entry(ch)
                .or_insert_with(|| Box::new(TrieNode::default()));
        }
        current.contact = Some(contact);
    }

    // ============================================================
    // ÉTAPE 5 — Parcours du Trie
    // ============================================================

    /// Recherche un contact par numéro exact.
    /// Retourne `Some(&Contact)` si trouvé, `None` sinon.
    pub fn search(&self, phone: &str) -> Option<&Contact> {
        let mut current = &self.root;
        for ch in phone.chars() {
            match current.children.get(&ch) {
                Some(node) => current = node,
                None => return None,
            }
        }
        current.contact.as_ref()
    }

    /// Retourne tous les contacts dont le numéro commence par `prefix`.
    pub fn starts_with(&self, prefix: &str) -> Vec<&Contact> {
        let mut current = &self.root;
        for ch in prefix.chars() {
            match current.children.get(&ch) {
                Some(node) => current = node,
                None => return vec![],
            }
        }
        // Collecte tous les contacts dans le sous-arbre
        let mut results = Vec::new();
        collect_contacts(current, &mut results);
        results
    }
}

/// Fonction récursive pour collecter tous les contacts d'un sous-arbre.
fn collect_contacts<'a>(node: &'a TrieNode, results: &mut Vec<&'a Contact>) {
    if let Some(ref contact) = node.contact {
        results.push(contact);
    }
    for child in node.children.values() {
        collect_contacts(child, results);
    }
}

// ============================================================
// ÉTAPE 6 — Génération du fichier PlantUML MindMap
// ============================================================

/// Génère le contenu d'un fichier PlantUML au format MindMap
/// représentant la structure du Trie.
pub fn generate_plantuml(trie: &Trie) -> String {
    let mut output = String::from("@startmindmap\n* Trie\n");
    generate_node_plantuml(&trie.root, &mut output, 1, "");
    output.push_str("@endmindmap\n");
    output
}

/// Fonction récursive qui génère les nœuds PlantUML.
fn generate_node_plantuml(node: &TrieNode, output: &mut String, depth: usize, prefix: &str) {
    // Trier les clés pour un affichage déterministe
    let mut keys: Vec<char> = node.children.keys().cloned().collect();
    keys.sort();

    for key in keys {
        let child = &node.children[&key];
        let stars = "*".repeat(depth + 1);
        let current_prefix = format!("{}{}", prefix, key);

        // Afficher le label : chiffre + nom du contact si c'est une feuille
        let label = if let Some(ref contact) = child.contact {
            format!("{} [{}]", current_prefix, contact.name)
        } else {
            current_prefix.clone()
        };

        output.push_str(&format!("{} {}\n", stars, label));
        generate_node_plantuml(child, output, depth + 1, &current_prefix);
    }
}

// ============================================================
// ÉTAPE 7 — Tests unitaires
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn make_contact(name: &str, phone: &str) -> Contact {
        Contact {
            name: name.to_string(),
            phone: phone.to_string(),
        }
    }

    // --- Tests : désérialisation JSON ---

    #[test]
    fn test_load_contacts_valid() {
        let json = r#"[{"name":"Alice","phone":"0612345678"}]"#;
        let contacts = load_contacts(json).unwrap();
        assert_eq!(contacts.len(), 1);
        assert_eq!(contacts[0].name, "Alice");
        assert_eq!(contacts[0].phone, "0612345678");
    }

    #[test]
    fn test_load_contacts_invalid_json() {
        let json = r#"[{"name":"Alice","phone":}]"#;
        assert!(load_contacts(json).is_err());
    }

    #[test]
    fn test_load_contacts_empty() {
        let json = r#"[]"#;
        let contacts = load_contacts(json).unwrap();
        assert!(contacts.is_empty());
    }

    // --- Tests : insertion dans le Trie ---

    #[test]
    fn test_insert_single() {
        let mut trie = Trie::new();
        trie.insert(make_contact("Alice", "0612345678"));
        assert!(trie.search("0612345678").is_some());
    }

    #[test]
    fn test_insert_multiple() {
        let mut trie = Trie::new();
        trie.insert(make_contact("Alice", "0612345678"));
        trie.insert(make_contact("Bob", "0623456789"));
        assert!(trie.search("0612345678").is_some());
        assert!(trie.search("0623456789").is_some());
    }

    #[test]
    fn test_insert_shared_prefix() {
        let mut trie = Trie::new();
        trie.insert(make_contact("Alice", "0612300001"));
        trie.insert(make_contact("Bob", "0612300002"));
        // Les deux numéros partagent le préfixe "061230000"
        let results = trie.starts_with("061230000");
        assert_eq!(results.len(), 2);
    }

    // --- Tests : recherche ---

    #[test]
    fn test_search_found() {
        let mut trie = Trie::new();
        trie.insert(make_contact("Alice", "0612345678"));
        let contact = trie.search("0612345678").unwrap();
        assert_eq!(contact.name, "Alice");
    }

    #[test]
    fn test_search_not_found() {
        let trie = Trie::new();
        assert!(trie.search("0612345678").is_none());
    }

    #[test]
    fn test_search_partial_number() {
        let mut trie = Trie::new();
        trie.insert(make_contact("Alice", "0612345678"));
        // Un préfixe seul ne doit pas matcher un contact complet
        assert!(trie.search("06123").is_none());
    }

    // --- Tests : autocomplétion par préfixe ---

    #[test]
    fn test_starts_with_found() {
        let mut trie = Trie::new();
        trie.insert(make_contact("Alice", "0612345678"));
        trie.insert(make_contact("Gabrielle", "0612398765"));
        let results = trie.starts_with("0612");
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn test_starts_with_no_match() {
        let mut trie = Trie::new();
        trie.insert(make_contact("Alice", "0612345678"));
        let results = trie.starts_with("0699");
        assert!(results.is_empty());
    }

    #[test]
    fn test_starts_with_exact_number() {
        let mut trie = Trie::new();
        trie.insert(make_contact("Alice", "0612345678"));
        let results = trie.starts_with("0612345678");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "Alice");
    }

    // --- Tests : génération PlantUML ---

    #[test]
    fn test_plantuml_contains_header() {
        let trie = Trie::new();
        let puml = generate_plantuml(&trie);
        assert!(puml.contains("@startmindmap"));
        assert!(puml.contains("@endmindmap"));
        assert!(puml.contains("* Trie"));
    }

    #[test]
    fn test_plantuml_contains_contact_name() {
        let mut trie = Trie::new();
        trie.insert(make_contact("Alice", "06123"));
        let puml = generate_plantuml(&trie);
        assert!(puml.contains("Alice"));
        assert!(puml.contains("06123"));
    }
}
