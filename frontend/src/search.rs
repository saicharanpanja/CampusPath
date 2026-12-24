/// Prüft, ob `text` den Suchbegriff enthält (Groß-/Kleinschreibung egal).
/// Ein leerer Suchbegriff passt immer.
pub fn matches_query(text: &str, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    text.to_lowercase().contains(&query)
}

/// Gibt nur die Einträge zurück, deren Name zum Suchbegriff passt.
/// `name_of` sagt, welcher Text eines Eintrags durchsucht wird.
pub fn filter_by_query<T: Clone>(items: &[T], query: &str, name_of: impl Fn(&T) -> &str) -> Vec<T> {
    items
        .iter()
        .filter(|item| matches_query(name_of(item), query))
        .cloned()
        .collect()
}

/// Text, wenn eine Liste leer ist: mit Suchbegriff "Nichts gefunden …", sonst "Keine Einträge …".
pub fn no_results(query: &str) -> String {
    let query = query.trim();
    if query.is_empty() {
        "Keine Einträge vorhanden.".to_string()
    } else {
        format!("Nichts gefunden für „{query}“.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignoriert_gross_und_kleinschreibung() {
        assert!(matches_query("A U101", "a u1"));
        assert!(matches_query("Oettingenstraße 67", "OETT"));
    }

    #[test]
    fn leere_suche_passt_immer() {
        assert!(matches_query("U120", ""));
        assert!(matches_query("U120", "   "));
    }

    #[test]
    fn findet_nichts_falsches() {
        assert!(!matches_query("U120", "B U"));
    }

    #[test]
    fn filtert_liste() {
        let rooms = vec![
            "A U101".to_string(),
            "B U102".to_string(),
            "U120".to_string(),
        ];
        let result = filter_by_query(&rooms, "u1", |r| r.as_str());
        assert_eq!(result, vec!["A U101", "B U102", "U120"]);
        let result = filter_by_query(&rooms, "b", |r| r.as_str());
        assert_eq!(result, vec!["B U102"]);
    }

    #[test]
    fn text_fuer_leere_liste() {
        assert_eq!(no_results(" xyz "), "Nichts gefunden für „xyz“.");
        assert_eq!(no_results(""), "Keine Einträge vorhanden.");
    }
}
