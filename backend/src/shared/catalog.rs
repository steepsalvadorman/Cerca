//! Canonical catalogs shared by more than one feature.
//!
//! The app keeps its own copy of both lists for display (labels, icons);
//! these are the copies that decide what the server accepts. Adding an
//! entry here is all it takes to open a trade or a district.

/// The trades a technician can work in and a job can ask for.
pub const TRADE_CATEGORIES: [&str; 12] = [
    "gasfiteria",
    "electricidad",
    "carpinteria",
    "pintura",
    "cerrajeria",
    "electrodomesticos",
    "jardineria",
    "climatizacion",
    "piscinas",
    "pozos",
    "tarrajeo",
    "construccion",
];

/// The districts Cerca operates in: the 43 of Lima Metropolitana and the
/// 7 of Callao (vacios-mvp.md, MVP-02, district-based zone for the MVP).
///
/// A job happens in exactly one district; a technician covers a list of
/// them. Matching is plain equality, which is why these are slugs rather
/// than display names: "Jesús María", "Jesus Maria" and "jesus maria"
/// would otherwise be three different places.
pub const DISTRICTS: [&str; 50] = [
    // Lima Metropolitana
    "ancon",
    "ate",
    "barranco",
    "brena",
    "carabayllo",
    "chaclacayo",
    "chorrillos",
    "cieneguilla",
    "comas",
    "el_agustino",
    "independencia",
    "jesus_maria",
    "la_molina",
    "la_victoria",
    "lima",
    "lince",
    "los_olivos",
    "lurigancho",
    "lurin",
    "magdalena_del_mar",
    "miraflores",
    "pachacamac",
    "pucusana",
    "pueblo_libre",
    "puente_piedra",
    "punta_hermosa",
    "punta_negra",
    "rimac",
    "san_bartolo",
    "san_borja",
    "san_isidro",
    "san_juan_de_lurigancho",
    "san_juan_de_miraflores",
    "san_luis",
    "san_martin_de_porres",
    "san_miguel",
    "santa_anita",
    "santa_maria_del_mar",
    "santa_rosa",
    "santiago_de_surco",
    "surquillo",
    "villa_el_salvador",
    "villa_maria_del_triunfo",
    // Callao
    "callao",
    "bellavista",
    "carmen_de_la_legua_reynoso",
    "la_perla",
    "la_punta",
    "ventanilla",
    "mi_peru",
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalogs_have_no_duplicates() {
        assert_eq!(TRADE_CATEGORIES.iter().collect::<HashSet<_>>().len(), TRADE_CATEGORIES.len());
        assert_eq!(DISTRICTS.iter().collect::<HashSet<_>>().len(), DISTRICTS.len());
    }

    #[test]
    fn district_slugs_are_plain_ascii() {
        for district in DISTRICTS {
            assert!(
                district.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
                "{district} must be a lowercase ascii slug"
            );
        }
    }
}
