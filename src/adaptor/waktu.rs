use jiff::Timestamp;

/// Saat ini menurut jam framework, dalam UTC. Hasilnya diberikan ke fungsi murni di kernel, jadi
/// jam yang dibekukan saat test (`travel_to`) ikut dipakai.
pub fn sekarang() -> Timestamp {
    laravel::now().timestamp()
}
