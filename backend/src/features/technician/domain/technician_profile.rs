use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct TechnicianProfile {
    pub id: i32,
    pub user_id: Uuid,
    pub name: String, // Joined from users table
    pub mono: String, // Generated from name (initials)
    pub oficio: String,
    pub rating: f64,
    pub reviews: i32,
    pub price_label: String,
    pub coverage_km: i32,
    pub available_days: Vec<String>,
    pub categories: Vec<String>,
    /// Slugs from `shared::catalog::DISTRICTS`. Empty means the
    /// technician has not said where they work, and matches no job.
    pub districts: Vec<String>,
    pub is_verified: bool,
    /// `+51` and nine digits. Private: never in `/providers`, only shown
    /// to the client of a job this technician is actively on.
    pub phone: Option<String>,
    /// Jobs this technician withdrew from after accepting (MVP-09). Shown
    /// on the profile: leaving costs a credit, and it also costs record.
    pub withdrawals: i32,
}

/// Below this many reviews a technician's average says nothing yet: a new
/// profile starts at 5.0, which used to rank it above someone with 4.8
/// over forty jobs (MVP-14). They are shown as "Nuevo" instead.
pub const MIN_REVIEWS_FOR_RATING: i32 = 3;

impl TechnicianProfile {
    pub fn is_new(&self) -> bool {
        self.reviews < MIN_REVIEWS_FOR_RATING
    }

    pub fn get_mono(name: &str) -> String {
        let parts: Vec<&str> = name.split_whitespace().collect();
        if parts.is_empty() {
            "?".to_string()
        } else if parts.len() == 1 {
            parts[0].chars().take(2).collect::<String>().to_uppercase()
        } else {
            let first = parts[0].chars().next().unwrap_or('?');
            let second = parts[1].chars().next().unwrap_or('?');
            format!("{}{}", first, second).to_uppercase()
        }
    }
}
