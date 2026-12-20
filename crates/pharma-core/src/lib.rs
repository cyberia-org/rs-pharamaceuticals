//! Pure-Rust pharmacy checklist and listing metadata.
//! Listing details are from Google Maps; catalog items are SAMPLE content.

pub const NAME: &str = "RS PHARMACEUTICALS";
pub const CATEGORY: &str = "Pharmacy / Chemist";
pub const ADDRESS: &str = "Mohunbagan Ave, B-Zone, Durgapur, West Bengal 713206";
pub const MAPS_URL: &str = "https://maps.app.goo.gl/Dfd6LPc9EuDZjnA86?g_st=ac";

#[derive(Debug, Clone, PartialEq)]
pub struct PharmacyItem {
    pub id: u32,
    pub name: &'static str,
    pub category: &'static str,
    pub note: &'static str,
}

pub const ITEMS: &[PharmacyItem] = &[
    PharmacyItem {
        id: 1,
        name: "Prescription Dispensing",
        category: "Prescription",
        note: "Branded and generic prescription medicines verified by licensed pharmacists.",
    },
    PharmacyItem {
        id: 2,
        name: "Chronic Care Refills",
        category: "Prescription",
        note: "Diabetes, cardiac, thyroid, and respiratory maintenance refills.",
    },
    PharmacyItem {
        id: 3,
        name: "OTC & Fever / Pain Relief",
        category: "OTC & Wellness",
        note: "Over-the-counter analgesics, antacids, ORS, and seasonal care.",
    },
    PharmacyItem {
        id: 4,
        name: "Vitamins & Nutrition",
        category: "OTC & Wellness",
        note: "Daily multivitamins, calcium, protein, and hydration supplements.",
    },
    PharmacyItem {
        id: 5,
        name: "BP & Glucometer Supplies",
        category: "Diagnostics & Care",
        note: "Blood glucose test strips, lancets, digital thermometers, and BP cuffs.",
    },
    PharmacyItem {
        id: 6,
        name: "First-Aid & Surgical Dressings",
        category: "Diagnostics & Care",
        note: "Sterile gauze, antiseptic solutions, bandages, and wound care kits.",
    },
];

/// Pharmacy items filtered by category; "All" (or empty) returns everything.
pub fn by_category(category: &str) -> Vec<&'static PharmacyItem> {
    ITEMS
        .iter()
        .filter(|item| {
            category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || item.category.eq_ignore_ascii_case(category)
        })
        .collect()
}

/// Counts unique valid item IDs in a comma-separated list, ignoring invalid/unknown IDs.
pub fn checklist_count(ids_csv: &str) -> usize {
    let mut seen: Vec<u32> = Vec::new();
    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if ITEMS.iter().any(|item| item.id == id) && !seen.contains(&id) {
                seen.push(id);
            }
        }
    }
    seen.len()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Hand-rolled JSON array of pharmacy items for a category.
pub fn services_json(category: &str) -> String {
    let rows: Vec<String> = by_category(category)
        .iter()
        .map(|item| {
            format!(
                "{{\"id\":{},\"name\":\"{}\",\"category\":\"{}\",\"note\":\"{}\"}}",
                item.id,
                esc(item.name),
                esc(item.category),
                esc(item.note)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_returns_full_list() {
        assert_eq!(by_category("All").len(), ITEMS.len());
        assert_eq!(by_category("").len(), ITEMS.len());
    }

    #[test]
    fn category_filter_case_insensitive() {
        assert_eq!(by_category("prescription").len(), 2);
        assert_eq!(by_category("OTC & WELLNESS").len(), 2);
        assert_eq!(by_category("diagnostics & care").len(), 2);
        assert!(by_category("unknown").is_empty());
    }

    #[test]
    fn ids_are_unique() {
        for item in ITEMS {
            assert_eq!(ITEMS.iter().filter(|t| t.id == item.id).count(), 1);
        }
    }

    #[test]
    fn checklist_counts_valid_unique_ids() {
        assert_eq!(checklist_count("1,2,2,6"), 3);
        assert_eq!(checklist_count("99,bad,,4"), 1);
        assert_eq!(checklist_count(""), 0);
    }

    #[test]
    fn json_shape() {
        let j = services_json("Diagnostics & Care");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("\"name\":\"BP & Glucometer Supplies\""));
        assert_eq!(services_json("none"), "[]");
    }

    #[test]
    fn listing_details_from_maps() {
        assert_eq!(NAME, "RS PHARMACEUTICALS");
        assert!(ADDRESS.contains("Mohunbagan Ave") && ADDRESS.contains("713206"));
        assert!(MAPS_URL.starts_with("https://maps.app.goo.gl/"));
    }
}
