use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct GeminiConfig {
    #[env("GOOGLE_CLOUD_PROJECT", required)]
    pub project_id: String,
    #[env("GOOGLE_CLOUD_LOCATION", default = "global")]
    pub location: String,
    #[env("GEMINI_MODEL", default = "gemini-4-hydrogen")]
    pub model: String,
}
