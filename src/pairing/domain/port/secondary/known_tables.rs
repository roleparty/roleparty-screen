pub trait KnownTables: Send + Sync {
    fn load(&self) -> Vec<String>;
    fn save(&self, fingerprint: &str);
}
