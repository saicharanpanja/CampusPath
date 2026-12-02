use crate::types::NavDraft;

/// GET /api/buildings
pub fn buildings_url() -> String {
    "/api/buildings".to_string()
}

/// GET /api/buildings/{id}
pub fn building_url(building_id: &str) -> String {
    format!("/api/buildings/{}", urlencoding::encode(building_id))
}

/// GET /api/buildings/{id}/route?from=..&to=..&barrier_free=..
/// `None`, solange Start oder Ziel fehlt.
pub fn route_url(building_id: &str, draft: &NavDraft) -> Option<String> {
    let from = draft.from.as_ref()?;
    let to = draft.to.as_ref()?;
    Some(format!(
        "/api/buildings/{}/route?from={}&to={}&barrier_free={}",
        urlencoding::encode(building_id),
        urlencoding::encode(from),
        urlencoding::encode(to),
        draft.barrier_free
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leerzeichen_werden_kodiert() {
        let draft = NavDraft {
            from: Some("A 014".to_string()),
            to: Some("A U101".to_string()),
            barrier_free: true,
        };
        assert_eq!(
            route_url("gsp1", &draft).unwrap(),
            "/api/buildings/gsp1/route?from=A%20014&to=A%20U101&barrier_free=true"
        );
    }

    #[test]
    fn ohne_ziel_keine_route() {
        let draft = NavDraft {
            from: Some("A 014".to_string()),
            ..NavDraft::default()
        };
        assert_eq!(route_url("gsp1", &draft), None);
    }

    #[test]
    fn gebaeude_adressen() {
        assert_eq!(buildings_url(), "/api/buildings");
        assert_eq!(building_url("oett67"), "/api/buildings/oett67");
    }
}
