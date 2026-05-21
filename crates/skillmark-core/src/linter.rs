use once_cell::sync::Lazy;
use regex::Regex;

use crate::model::{Category, Diagnostic, Severity, Skill};

// ---------------------------------------------------------------------------
// Helper to create a diagnostic
// ---------------------------------------------------------------------------

fn warn(rule_id: &str, message: String, skill: &Skill, category: Category) -> Diagnostic {
    Diagnostic {
        rule_id: rule_id.to_string(),
        severity: Severity::Warning,
        message,
        path: skill.path.clone(),
        span: None,
        fix_available: false,
        category,
    }
}

fn info(rule_id: &str, message: String, skill: &Skill, category: Category) -> Diagnostic {
    Diagnostic {
        rule_id: rule_id.to_string(),
        severity: Severity::Info,
        message,
        path: skill.path.clone(),
        span: None,
        fix_available: false,
        category,
    }
}

// ---------------------------------------------------------------------------
// Regex patterns (compiled once via Lazy)
// ---------------------------------------------------------------------------

static TRIGGER_PATTERNS: Lazy<Vec<Regex>> = Lazy::new(|| {
    vec![
        Regex::new(r"(?i)\buse\s+(this\s+skill\s+)?when\b").unwrap(),
        Regex::new(r"(?i)\bwhen\s+the\s+(user|developer|agent)\b").unwrap(),
        Regex::new(r"(?i)\bactivate\s+(this\s+)?(skill\s+)?(when|for|if)\b").unwrap(),
        Regex::new(r"(?i)\binvoke\s+(this\s+)?(skill\s+)?(when|for|if)\b").unwrap(),
        Regex::new(r"(?i)\btrigger(s|ed)?\s+(when|on|by)\b").unwrap(),
        Regex::new(r"(?i)\bapplies?\s+(when|to|if)\b").unwrap(),
    ]
});

static PASSIVE_PREFIXES: Lazy<Vec<Regex>> = Lazy::new(|| {
    vec![
        Regex::new(r"(?i)^this\s+skill\s+(is|was|will|can|should|does|provides|helps|allows|enables|handles|manages|performs)").unwrap(),
        Regex::new(r"(?i)^(is|was|will\s+be)\s+used\s+(to|for|when)").unwrap(),
        Regex::new(r"(?i)^(a|an|the)\s+(skill|tool|helper|utility)\s+(that|which|for)").unwrap(),
        Regex::new(r"(?i)^(provides?|offers?|gives?|enables?|allows?|helps?)\s").unwrap(),
        Regex::new(r"(?i)^(designed|intended|meant|built|created)\s+(to|for)\b").unwrap(),
    ]
});

static VAGUE_PATTERNS: Lazy<Vec<Regex>> = Lazy::new(|| {
    vec![
        Regex::new(r"(?i)^helps?\s+(with|the|you)\b").unwrap(),
        Regex::new(r"(?i)^a\s+tool\s+(for|to|that)\b").unwrap(),
        Regex::new(r"(?i)^an?\s+(useful|helpful|handy|simple|basic|generic)\s+(skill|tool)\b").unwrap(),
        Regex::new(r"(?i)^(does|handles?)\s+(stuff|things|various|everything|anything)\b").unwrap(),
        Regex::new(r"(?i)\b(various|miscellaneous|general[- ]purpose|multi[- ]purpose|all[- ]purpose)\s+(tasks?|things?|operations?|functions?)\b").unwrap(),
        Regex::new(r"(?i)^(utility|helper)\s+(for|to|that|skill)\b").unwrap(),
    ]
});

static ACTION_VERBS: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(use|run|execute|invoke|call|apply|generate|create|build|deploy|configure|set\s+up|install|validate|check|lint|test|format|transform|convert|parse|analyze|scan|detect|fix|migrate|upgrade|refactor|optimize|monitor|debug|log|trace|fetch|pull|push|sync|upload|download|export|import|send|render|compile|bundle|serve|start|stop|restart|reset|clean|scaffold|bootstrap|initialize|provision|authenticate|authorize)\b").unwrap()
});

static FILLER_PATTERNS: Lazy<Vec<Regex>> = Lazy::new(|| {
    vec![
        Regex::new(r"(?i)\bas\s+you\s+(probably\s+)?(already\s+)?know\b").unwrap(),
        Regex::new(r"(?i)\bit\s+is\s+(widely|generally|commonly)\s+known\s+that\b").unwrap(),
        Regex::new(r"(?i)\b(remember|note|keep\s+in\s+mind)\s+that\s+(all|every|most)\b").unwrap(),
        Regex::new(r"(?i)\bin\s+(today's|the\s+modern|the\s+current)\s+(world|landscape|ecosystem)\b").unwrap(),
        Regex::new(r"(?i)\bthis\s+is\s+(important|crucial|critical|essential|vital)\s+because\b").unwrap(),
        Regex::new(r"(?i)\b(best\s+practices?\s+dictate|industry\s+standard\s+is|it\s+is\s+recommended)\b").unwrap(),
        Regex::new(r"(?i)\bfor\s+more\s+(information|details),?\s+see\s+(the\s+)?(official\s+)?documentation\b").unwrap(),
    ]
});

static TODO_PATTERN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(TODO|FIXME|TBD|CHANGEME|XXX)\b").unwrap()
});

static GOTCHA_HEADING: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(gotcha|pitfall|caveat|known\s+issue)").unwrap()
});

static VALIDATION_HEADING: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(validat|verif|test|check)").unwrap()
});

static EXAMPLES_HEADING: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)example").unwrap()
});

static TROUBLESHOOTING_HEADING: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)troubleshoot|error\s*handling|common\s*issues").unwrap()
});

// I013 (Tier 2): negative-trigger phrases that explicitly disambiguate when
// NOT to use a skill. The guide proposes these as the canonical fix for
// overtriggering ("Do NOT use for X (use Y skill instead)").
static NEGATIVE_TRIGGER: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(do\s*not|don't)\s+use\b|\binstead\s+use\b|\bnot\s+for\b|\buse\s+\w[\w-]*\s+(skill\s+)?instead\b").unwrap()
});

// I011: body language indicating an MCP integration. If the body references
// MCP but the skill doesn't declare metadata.mcp-server, that's worth flagging.
static MCP_BODY: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\bmcp\b|\bmodel\s+context\s+protocol\b").unwrap()
});

// I014 (Tier 2): imperative validation language in prose. The guide's
// "Instructions not followed" troubleshooting notes that code is deterministic
// where language interpretation isn't, and recommends bundling a script for
// critical validations.
static VALIDATION_PROSE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(verify|validate|ensure|must\s+check|critical)\b").unwrap()
});

// ---------------------------------------------------------------------------
// Main entry point
// ---------------------------------------------------------------------------

/// Lint a parsed Skill for best-practice warnings (W001-W028) and info (I001-I016).
pub fn lint(skill: &Skill) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();

    let desc = skill.frontmatter.description.as_deref().unwrap_or("");
    let name = skill.frontmatter.name.as_deref().unwrap_or("");

    // -- Content size warnings --
    // W001
    if skill.body.line_count > 500 {
        diagnostics.push(warn(
            "W001",
            format!("body has {} lines (>500); consider splitting into referenced files", skill.body.line_count),
            skill,
            Category::ContentEfficiency,
        ));
    }

    // W002: per "The Complete Guide to Building Skills for Claude" troubleshooting,
    // keep SKILL.md under 5,000 words. Move detail to references/ for progressive disclosure.
    if skill.body.word_count > 5000 {
        diagnostics.push(warn(
            "W002",
            format!("body has {} words (>5000); consider splitting into referenced files", skill.body.word_count),
            skill,
            Category::ContentEfficiency,
        ));
    }

    // -- Description quality --
    let has_trigger = TRIGGER_PATTERNS.iter().any(|p| p.is_match(desc));

    // W003
    if !desc.is_empty() && desc.len() < 50 {
        diagnostics.push(warn(
            "W003",
            format!("description is only {} chars (<50); consider being more descriptive", desc.len()),
            skill,
            Category::DescriptionQuality,
        ));
    }

    // W004
    if !desc.is_empty() && !has_trigger {
        diagnostics.push(warn(
            "W004",
            "description lacks trigger language (e.g. 'Use this skill when...')".into(),
            skill,
            Category::DescriptionQuality,
        ));
    }

    // W005: passive voice AND no trigger language
    if !desc.is_empty() && !has_trigger {
        let is_passive = PASSIVE_PREFIXES.iter().any(|p| p.is_match(desc));
        if is_passive {
            diagnostics.push(warn(
                "W005",
                "description starts with passive voice; lead with when/how to use this skill".into(),
                skill,
                Category::DescriptionQuality,
            ));
        }
    }

    // W007: name contains TODO/FIXME etc
    if !name.is_empty() && TODO_PATTERN.is_match(name) {
        diagnostics.push(warn(
            "W007",
            "name contains placeholder marker (TODO/FIXME/TBD/CHANGEME/XXX)".into(),
            skill,
            Category::DescriptionQuality,
        ));
    }

    // W008: description contains TODO/FIXME etc
    if !desc.is_empty() && TODO_PATTERN.is_match(desc) {
        diagnostics.push(warn(
            "W008",
            "description contains placeholder marker (TODO/FIXME/TBD/CHANGEME/XXX)".into(),
            skill,
            Category::DescriptionQuality,
        ));
    }

    // W020: vague anti-patterns
    if !desc.is_empty() && VAGUE_PATTERNS.iter().any(|p| p.is_match(desc)) {
        diagnostics.push(warn(
            "W020",
            "description matches a vague anti-pattern; be more specific".into(),
            skill,
            Category::DescriptionQuality,
        ));
    }

    // W023: lacks action verbs
    if !desc.is_empty() && !ACTION_VERBS.is_match(desc) {
        diagnostics.push(warn(
            "W023",
            "description lacks action verbs; include what the skill does".into(),
            skill,
            Category::DescriptionQuality,
        ));
    }

    // -- Body quality --
    // W006
    if skill.body.has_placeholder_text {
        diagnostics.push(warn(
            "W006",
            "body contains placeholder text".into(),
            skill,
            Category::ComposabilityClarity,
        ));
    }

    // W009
    if skill.body.headings.is_empty() {
        diagnostics.push(warn(
            "W009",
            "body has no headings; consider adding structure".into(),
            skill,
            Category::ComposabilityClarity,
        ));
    }

    // W021: filler phrases (>= 2 distinct matches)
    {
        let distinct_count = FILLER_PATTERNS
            .iter()
            .filter(|p| p.is_match(&skill.body.raw))
            .count();
        if distinct_count >= 2 {
            diagnostics.push(warn(
                "W021",
                format!("body contains {} distinct filler phrases; tighten the prose", distinct_count),
                skill,
                Category::ComposabilityClarity,
            ));
        }
    }

    // W024: reference files in scripts/references/assets dirs not mentioned in body
    check_unreferenced_files(skill, &mut diagnostics);

    // W029: README.md inside the skill folder. Guide forbids this — all docs
    // belong in SKILL.md or references/. Repo-level READMEs (above the skill
    // folder) are fine and unaffected.
    check_no_readme_in_skill(skill, &mut diagnostics);

    // -- Info rules --
    // I001
    if !skill.file_tree.has_scripts {
        diagnostics.push(info(
            "I001",
            "no scripts/ directory found".into(),
            skill,
            Category::ScriptQuality,
        ));
    }

    // I002
    if !skill.file_tree.has_references {
        diagnostics.push(info(
            "I002",
            "no references/ directory found".into(),
            skill,
            Category::Discoverability,
        ));
    }

    // I003
    if !skill.file_tree.has_assets {
        diagnostics.push(info(
            "I003",
            "no assets/ directory found".into(),
            skill,
            Category::Discoverability,
        ));
    }

    // I004
    if !skill.file_tree.has_examples {
        diagnostics.push(info(
            "I004",
            "no examples/ directory found".into(),
            skill,
            Category::Discoverability,
        ));
    }

    // I005: no heading with gotcha/pitfall/caveat/known issue
    {
        let has_gotcha = skill
            .body
            .headings
            .iter()
            .any(|h| GOTCHA_HEADING.is_match(&h.text));
        if !has_gotcha {
            diagnostics.push(info(
                "I005",
                "no heading for gotchas/pitfalls/caveats/known issues".into(),
                skill,
                Category::Discoverability,
            ));
        }
    }

    // I006: no heading with validation/verification/test/check
    {
        let has_validation = skill
            .body
            .headings
            .iter()
            .any(|h| VALIDATION_HEADING.is_match(&h.text));
        if !has_validation {
            diagnostics.push(info(
                "I006",
                "no heading for validation/verification/testing".into(),
                skill,
                Category::Discoverability,
            ));
        }
    }

    // I007: per guide's recommended SKILL.md template, an `## Examples`
    // section helps Claude understand intended usage patterns.
    {
        let has_examples_heading = skill
            .body
            .headings
            .iter()
            .any(|h| EXAMPLES_HEADING.is_match(&h.text));
        if !has_examples_heading {
            diagnostics.push(info(
                "I007",
                "no heading for examples (e.g. '## Examples')".into(),
                skill,
                Category::Discoverability,
            ));
        }
    }

    // I008: guide's recommended SKILL.md template includes a `## Troubleshooting`
    // section with Error/Cause/Solution sub-pattern. Distinct from I005 (gotchas
    // are *known limitations*; troubleshooting is *runtime error recovery*).
    {
        let has_troubleshooting = skill
            .body
            .headings
            .iter()
            .any(|h| TROUBLESHOOTING_HEADING.is_match(&h.text));
        if !has_troubleshooting {
            diagnostics.push(info(
                "I008",
                "no heading for troubleshooting / error handling / common issues".into(),
                skill,
                Category::Discoverability,
            ));
        }
    }

    // I012: no license field AND no LICENSE file
    if skill.frontmatter.license.is_none() {
        let has_license_file = skill.file_tree.files.iter().any(|f| {
            f.file_name()
                .map(|n| {
                    let lower = n.to_string_lossy().to_lowercase();
                    lower == "license" || lower.starts_with("license.")
                })
                .unwrap_or(false)
        });
        if !has_license_file {
            diagnostics.push(info(
                "I012",
                "no license field and no LICENSE file found".into(),
                skill,
                Category::Discoverability,
            ));
        }
    }

    // I013 (Tier 2): description lacks negative-trigger phrasing.
    // The guide recommends negative triggers as the remediation for
    // overtriggering. Many skills won't need this — gated behind
    // --experimental so it doesn't generate noise by default.
    if !desc.is_empty() && !NEGATIVE_TRIGGER.is_match(desc) {
        diagnostics.push(info(
            "I013",
            "description has no negative-trigger phrasing (e.g. \"Do NOT use for X\", \"use Y instead\"); consider adding if the skill overtriggers".into(),
            skill,
            Category::DescriptionQuality,
        ));
    }

    // I009/I010/I011: suggested metadata keys (author, version, mcp-server).
    // Per the guide's Reference B "All optional fields" these are *Suggested*
    // — not required by spec, but improve discoverability and downstream
    // tooling. I011 is conditional on the body discussing MCP at all, so
    // non-MCP skills aren't nagged.
    {
        let metadata_has = |key: &str| -> bool {
            match skill.frontmatter.metadata.as_ref() {
                Some(serde_yaml::Value::Mapping(m)) => {
                    m.contains_key(serde_yaml::Value::String(key.to_string()))
                }
                _ => false,
            }
        };

        if !metadata_has("author") {
            diagnostics.push(info(
                "I009",
                "no `metadata.author` declared; guide suggests including it".into(),
                skill,
                Category::Discoverability,
            ));
        }
        if !metadata_has("version") {
            diagnostics.push(info(
                "I010",
                "no `metadata.version` declared; guide suggests including it".into(),
                skill,
                Category::Discoverability,
            ));
        }
        if MCP_BODY.is_match(&skill.body.raw) && !metadata_has("mcp-server") {
            diagnostics.push(info(
                "I011",
                "body mentions MCP but no `metadata.mcp-server` declared".into(),
                skill,
                Category::Discoverability,
            ));
        }
    }

    // I014 (Tier 2): heavy validation prose without a scripts/ directory.
    // Scored under ScriptQuality, but note that when has_scripts=false the
    // scorer auto-passes that category — so this rule's diagnostic surfaces
    // even though the score won't reflect it. That's acceptable: the value is
    // the warning itself, pointing authors at the guide's recommendation to
    // implement critical validations as code rather than prose.
    if !skill.file_tree.has_scripts {
        let match_count = VALIDATION_PROSE.find_iter(&skill.body.raw).count();
        if match_count >= 3 {
            diagnostics.push(info(
                "I014",
                format!(
                    "body uses {match_count} imperative validation phrases but no scripts/ directory; consider implementing critical validations as code"
                ),
                skill,
                Category::ScriptQuality,
            ));
        }
    }

    // I015: description keyword diversity < 2 trigger scenarios
    if !desc.is_empty() {
        let trigger_count = TRIGGER_PATTERNS
            .iter()
            .filter(|p| p.is_match(desc))
            .count();
        if trigger_count < 2 {
            diagnostics.push(info(
                "I015",
                "description has fewer than 2 trigger scenarios; consider adding more context".into(),
                skill,
                Category::DescriptionQuality,
            ));
        }
    }

    // I016: progressive disclosure ratio.
    //
    // The guide describes a three-level disclosure system (frontmatter → body
    // → linked files). A healthy skill keeps SKILL.md focused and moves detail
    // into references/. Compute:
    //
    //     ratio = referenced_content_bytes / (body_bytes + referenced_content_bytes)
    //
    // and fire when ratio < I016_RATIO_THRESHOLD on bodies above
    // I016_MIN_BODY_BYTES — small skills don't need progressive disclosure.
    {
        const I016_MIN_BODY_BYTES: usize = 2000;
        const I016_RATIO_THRESHOLD: f64 = 0.2;

        let body_bytes = skill.body.raw.len();
        if body_bytes >= I016_MIN_BODY_BYTES {
            let ref_bytes = skill.file_tree.total_content_size;
            let total = body_bytes + ref_bytes;
            let ratio = if total == 0 {
                0.0
            } else {
                ref_bytes as f64 / total as f64
            };
            if ratio < I016_RATIO_THRESHOLD {
                diagnostics.push(info(
                    "I016",
                    format!(
                        "progressive disclosure ratio is {:.2} (<{:.2}); move detail from SKILL.md to references/",
                        ratio, I016_RATIO_THRESHOLD
                    ),
                    skill,
                    Category::ContentEfficiency,
                ));
            }
        }
    }

    diagnostics
}

// ---------------------------------------------------------------------------
// W024: files in scripts/references/assets not mentioned in body
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// W029: README.md inside the skill folder
// ---------------------------------------------------------------------------

fn check_no_readme_in_skill(skill: &Skill, diagnostics: &mut Vec<Diagnostic>) {
    let Ok(entries) = std::fs::read_dir(&skill.path) else {
        return;
    };
    for entry in entries.flatten() {
        if !entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
            continue;
        }
        let name = entry.file_name();
        let lower = name.to_string_lossy().to_lowercase();
        if lower == "readme" || lower.starts_with("readme.") {
            diagnostics.push(warn(
                "W029",
                format!(
                    "'{}' found inside skill folder; documentation belongs in SKILL.md or references/",
                    name.to_string_lossy()
                ),
                skill,
                Category::ComposabilityClarity,
            ));
            return;
        }
    }
}

fn check_unreferenced_files(skill: &Skill, diagnostics: &mut Vec<Diagnostic>) {
    let subdirs = ["scripts", "references", "assets"];
    let body_lower = skill.body.raw.to_lowercase();

    for subdir in &subdirs {
        let dir_path = skill.path.join(subdir);
        if !dir_path.is_dir() {
            continue;
        }
        if let Ok(entries) = std::fs::read_dir(&dir_path) {
            for entry in entries.flatten() {
                if entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                    let name = entry.file_name();
                    let name_str = name.to_string_lossy();
                    // Check if file name appears anywhere in body
                    if !body_lower.contains(&name_str.to_lowercase()) {
                        diagnostics.push(warn(
                            "W024",
                            format!("file '{}/{}' exists but is not referenced in the body", subdir, name_str),
                            skill,
                            Category::ContentEfficiency,
                        ));
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::load_skill;
    use std::fs;
    use tempfile::TempDir;

    fn make_skill_parsed(dir: &std::path::Path, content: &str) -> Skill {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("SKILL.md"), content).unwrap();
        load_skill(dir).unwrap()
    }

    fn has_rule(diags: &[Diagnostic], rule_id: &str) -> bool {
        diags.iter().any(|d| d.rule_id == rule_id)
    }

    #[test]
    fn test_w001_too_many_lines() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        // 501 lines of body content
        let body_lines = "line\n".repeat(501);
        let content = format!(
            "---\nname: my-skill\ndescription: Use this skill when you need to validate large files with action verbs like check and parse\n---\n{}",
            body_lines
        );
        let skill = make_skill_parsed(&skill_dir, &content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "W001"), "expected W001, got: {diags:?}");
    }

    #[test]
    fn test_w002_fires_above_5000_words() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        // 5001 words (one per line)
        let body = "word\n".repeat(5001);
        let content = format!(
            "---\nname: my-skill\ndescription: Use this skill when validating files with verbs like check, parse, run\n---\n{body}"
        );
        let skill = make_skill_parsed(&skill_dir, &content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "W002"), "expected W002, got: {diags:?}");
    }

    #[test]
    fn test_w002_does_not_fire_at_5000_words() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        // Exactly 5000 words — boundary should not fire (rule is strictly greater than).
        let body = "word\n".repeat(5000);
        let content = format!(
            "---\nname: my-skill\ndescription: Use this skill when validating files with verbs like check, parse, run\n---\n{body}"
        );
        let skill = make_skill_parsed(&skill_dir, &content);
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "W002"),
            "W002 should not fire at exactly 5000 words, got: {diags:?}"
        );
    }

    #[test]
    fn test_w002_does_not_fire_on_short_body() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files with verbs like check, parse, run\n---\n# Heading\n\nA short body.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "W002"),
            "W002 should not fire on short body, got: {diags:?}"
        );
    }

    #[test]
    fn test_w002_message_mentions_words() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let body = "word\n".repeat(5001);
        let content = format!(
            "---\nname: my-skill\ndescription: Use this skill when validating files with verbs like check, parse, run\n---\n{body}"
        );
        let skill = make_skill_parsed(&skill_dir, &content);
        let diags = lint(&skill);
        let w002 = diags.iter().find(|d| d.rule_id == "W002").expect("W002 must fire");
        assert!(
            w002.message.contains("words"),
            "W002 message should mention 'words', got: {}",
            w002.message
        );
    }

    #[test]
    fn test_w003_short_description() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Short desc\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "W003"), "expected W003, got: {diags:?}");
    }

    #[test]
    fn test_w004_no_trigger_language() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: This skill formats code and checks for errors in source files across the project\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "W004"), "expected W004, got: {diags:?}");
    }

    #[test]
    fn test_w004_passes_with_trigger_language() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when you need to format and lint source files across the project\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(!has_rule(&diags, "W004"), "W004 should not fire, got: {diags:?}");
    }

    #[test]
    fn test_w009_no_headings() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when you need to validate and check files\n---\nJust plain text body with no headings at all.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "W009"), "expected W009, got: {diags:?}");
    }

    #[test]
    fn test_w005_passive_voice() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: This skill is used for formatting and checking source code across projects\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "W005"), "expected W005, got: {diags:?}");
    }

    #[test]
    fn test_w020_vague_description() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Helps with various tasks and operations in the codebase\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "W020"), "expected W020, got: {diags:?}");
    }

    #[test]
    fn test_i001_no_scripts() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when you need to validate and check files\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "I001"), "expected I001, got: {diags:?}");
    }

    #[test]
    fn test_i012_no_license() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when you need to validate and check files\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "I012"), "expected I012, got: {diags:?}");
    }

    #[test]
    fn test_i007_no_examples_heading() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Overview\n\nSome body.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "I007"), "expected I007, got: {diags:?}");
    }

    #[test]
    fn test_i007_passes_with_examples_heading() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Overview\n\n## Examples\n\nExample 1.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "I007"),
            "I007 should not fire when an Examples heading exists, got: {diags:?}"
        );
    }

    #[test]
    fn test_i007_passes_with_example_subheading() {
        // Singular 'Example' inside a nested heading is also acceptable.
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Overview\n\n### Example 1: Basic usage\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "I007"),
            "I007 should not fire on 'Example 1' subheading, got: {diags:?}"
        );
    }

    #[test]
    fn test_i007_does_not_match_body_text() {
        // Regex must match against headings only, not arbitrary body text.
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Overview\n\nFor example, you might do X.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(
            has_rule(&diags, "I007"),
            "I007 should fire — no Examples heading despite 'For example' in body, got: {diags:?}"
        );
    }

    #[test]
    fn test_i008_no_troubleshooting_heading() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Overview\n\n## Examples\n\nNo troubleshooting section.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "I008"), "expected I008, got: {diags:?}");
    }

    #[test]
    fn test_i008_passes_with_troubleshooting_heading() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Overview\n\n## Troubleshooting\n\nError: foo\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "I008"),
            "I008 should not fire when Troubleshooting heading exists, got: {diags:?}"
        );
    }

    #[test]
    fn test_i008_passes_with_common_issues_heading() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n## Common Issues\n\nFoo.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "I008"),
            "I008 should not fire on 'Common Issues' heading, got: {diags:?}"
        );
    }

    #[test]
    fn test_i008_passes_with_error_handling_heading() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n## Error Handling\n\nFoo.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "I008"),
            "I008 should not fire on 'Error Handling' heading, got: {diags:?}"
        );
    }

    #[test]
    fn test_i008_not_satisfied_by_gotcha_heading() {
        // I005 (gotchas) and I008 (troubleshooting) are distinct concepts.
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n## Gotchas\n\nFoo.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(
            has_rule(&diags, "I008"),
            "I008 should still fire — a 'Gotchas' heading satisfies I005 but not I008, got: {diags:?}"
        );
    }

    #[test]
    fn test_i013_fires_when_description_lacks_negative_trigger() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating and checking source files across the project\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "I013"), "expected I013, got: {diags:?}");
    }

    #[test]
    fn test_i013_passes_with_do_not_use_for() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files. Do NOT use for simple text formatting.\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(!has_rule(&diags, "I013"), "I013 should not fire, got: {diags:?}");
    }

    #[test]
    fn test_i013_passes_with_dont_use() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files. Don't use it for code linting.\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(!has_rule(&diags, "I013"), "I013 should not fire, got: {diags:?}");
    }

    #[test]
    fn test_i013_passes_with_use_x_instead() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files. For exploration, use data-viz skill instead.\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(!has_rule(&diags, "I013"), "I013 should not fire, got: {diags:?}");
    }

    #[test]
    fn test_i013_passes_with_not_for() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating CSV files. Not for binary data formats.\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(!has_rule(&diags, "I013"), "I013 should not fire, got: {diags:?}");
    }

    #[test]
    fn test_w029_readme_md_inside_skill_folder() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Heading\nBody\n";
        let _ = make_skill_parsed(&skill_dir, content);
        fs::write(skill_dir.join("README.md"), "human README").unwrap();
        // Re-load to pick up the new file
        let skill = crate::discovery::load_skill(&skill_dir).unwrap();
        let diags = lint(&skill);
        assert!(has_rule(&diags, "W029"), "expected W029, got: {diags:?}");
    }

    #[test]
    fn test_w029_lowercase_readme_also_caught() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Heading\nBody\n";
        let _ = make_skill_parsed(&skill_dir, content);
        fs::write(skill_dir.join("readme.md"), "human README").unwrap();
        let skill = crate::discovery::load_skill(&skill_dir).unwrap();
        let diags = lint(&skill);
        assert!(has_rule(&diags, "W029"), "expected W029, got: {diags:?}");
    }

    #[test]
    fn test_w029_readme_with_other_extension() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Heading\nBody\n";
        let _ = make_skill_parsed(&skill_dir, content);
        fs::write(skill_dir.join("README.txt"), "human README").unwrap();
        let skill = crate::discovery::load_skill(&skill_dir).unwrap();
        let diags = lint(&skill);
        assert!(has_rule(&diags, "W029"), "expected W029 for README.txt, got: {diags:?}");
    }

    #[test]
    fn test_w029_does_not_fire_without_readme() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "W029"),
            "W029 should not fire without a README, got: {diags:?}"
        );
    }

    #[test]
    fn test_w029_ignores_repo_level_readme() {
        // README.md in a parent directory should not trigger.
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        // Place a README one level above the skill folder.
        fs::write(dir.path().join("README.md"), "repo README").unwrap();
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "W029"),
            "W029 must ignore READMEs outside the skill folder, got: {diags:?}"
        );
    }

    #[test]
    fn test_i016_does_not_fire_on_small_skill() {
        // Tiny bodies are exempt — the guide doesn't expect progressive
        // disclosure for trivial skills.
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating and checking files\n---\nShort body.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "I016"),
            "I016 should not fire on a small body, got: {diags:?}"
        );
    }

    #[test]
    fn test_i016_fires_on_large_skill_with_no_refs() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        // ~3kb body, no references at all.
        let body = "Long line of content for the skill body.\n".repeat(80);
        let content = format!(
            "---\nname: my-skill\ndescription: Use this skill when validating and checking files\n---\n{body}"
        );
        let skill = make_skill_parsed(&skill_dir, &content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "I016"), "expected I016, got: {diags:?}");
    }

    #[test]
    fn test_i016_passes_on_large_skill_with_good_ratio() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let body = "Body content.\n".repeat(150); // ~2kb
        let content = format!(
            "---\nname: my-skill\ndescription: Use this skill when validating and checking files\n---\n{body}"
        );
        let _ = make_skill_parsed(&skill_dir, &content);
        // Add references/ with substantial content — at least 25% of total.
        let refs_dir = skill_dir.join("references");
        fs::create_dir_all(&refs_dir).unwrap();
        fs::write(refs_dir.join("guide.md"), "x".repeat(4000)).unwrap();
        let skill = crate::discovery::load_skill(&skill_dir).unwrap();
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "I016"),
            "I016 should not fire when ratio is healthy, got: {diags:?}"
        );
    }

    #[test]
    fn test_i016_fires_when_ratio_below_threshold() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        // Large body, tiny reference — ratio well under 0.2.
        let body = "Body content for the skill.\n".repeat(200); // ~5kb
        let content = format!(
            "---\nname: my-skill\ndescription: Use this skill when validating and checking files\n---\n{body}"
        );
        let _ = make_skill_parsed(&skill_dir, &content);
        let refs_dir = skill_dir.join("references");
        fs::create_dir_all(&refs_dir).unwrap();
        fs::write(refs_dir.join("note.md"), "tiny").unwrap();
        let skill = crate::discovery::load_skill(&skill_dir).unwrap();
        let diags = lint(&skill);
        assert!(
            has_rule(&diags, "I016"),
            "I016 should fire when ratio < 0.2, got: {diags:?}"
        );
    }

    #[test]
    fn test_i009_fires_when_author_missing() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "I009"), "expected I009, got: {diags:?}");
    }

    #[test]
    fn test_i009_passes_when_author_present() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\nmetadata:\n  author: nobody\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(!has_rule(&diags, "I009"), "I009 should not fire, got: {diags:?}");
    }

    #[test]
    fn test_i010_fires_when_version_missing() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Heading\nBody\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "I010"), "expected I010, got: {diags:?}");
    }

    #[test]
    fn test_i011_fires_when_mcp_referenced_without_metadata() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Heading\n\nThis skill talks to the MCP server.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "I011"), "expected I011, got: {diags:?}");
    }

    #[test]
    fn test_i011_does_not_fire_without_mcp_language() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\n---\n# Heading\n\nNothing related here.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "I011"),
            "I011 should not fire without MCP language, got: {diags:?}"
        );
    }

    #[test]
    fn test_i011_passes_when_mcp_server_declared() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when validating files\nmetadata:\n  mcp-server: some-server\n---\n# Heading\n\nThis skill talks to the MCP server.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(!has_rule(&diags, "I011"), "I011 should not fire, got: {diags:?}");
    }

    #[test]
    fn test_i014_fires_with_validation_prose_no_scripts() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when checking files\n---\n# Steps\n\nVerify the format. Validate the schema. Ensure data integrity.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "I014"), "expected I014, got: {diags:?}");
    }

    #[test]
    fn test_i014_does_not_fire_with_scripts_present() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when checking files\n---\n# Steps\n\nVerify the format. Validate the schema. Ensure data integrity.\n";
        let _ = make_skill_parsed(&skill_dir, content);
        fs::create_dir_all(skill_dir.join("scripts")).unwrap();
        fs::write(skill_dir.join("scripts").join("check.py"), "print('ok')").unwrap();
        let skill = crate::discovery::load_skill(&skill_dir).unwrap();
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "I014"),
            "I014 should not fire when scripts/ exists, got: {diags:?}"
        );
    }

    #[test]
    fn test_i014_does_not_fire_below_threshold() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        // Only 2 matches — below the 3-match threshold.
        let content = "---\nname: my-skill\ndescription: Use this skill when checking files\n---\n# Steps\n\nVerify the format. Validate the schema.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "I014"),
            "I014 should not fire below 3 matches, got: {diags:?}"
        );
    }

    #[test]
    fn test_i014_fires_at_three_matches() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        // Boundary: exactly 3 distinct keywords.
        let content = "---\nname: my-skill\ndescription: Use this skill when checking files\n---\n# Steps\n\nVerify foo. Validate bar. Ensure baz.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "I014"), "expected I014 at 3 matches, got: {diags:?}");
    }

    #[test]
    fn test_i014_does_not_fire_on_clean_body() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when checking files\n---\n# Steps\n\nDo the thing then return.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(
            !has_rule(&diags, "I014"),
            "I014 should not fire on clean body, got: {diags:?}"
        );
    }

    #[test]
    fn test_w021_filler_phrases() {
        let dir = TempDir::new().unwrap();
        let skill_dir = dir.path().join("my-skill");
        let content = "---\nname: my-skill\ndescription: Use this skill when you need to validate and check files\n---\n# Heading\nAs you probably know, this is important. It is widely known that best practices dictate doing things right.\n";
        let skill = make_skill_parsed(&skill_dir, content);
        let diags = lint(&skill);
        assert!(has_rule(&diags, "W021"), "expected W021, got: {diags:?}");
    }
}
