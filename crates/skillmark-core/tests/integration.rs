use skillmark_core::config::Config;
use skillmark_core::discovery::load_skill;
use skillmark_core::linter::lint;
use skillmark_core::scorer::score;
use skillmark_core::security::scan as scan_security;
use skillmark_core::validator::validate;
use std::path::Path;

#[test]
fn test_full_pipeline_valid_skill() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("tests/fixtures/valid-skill");

    // Validate
    let errors = validate(&fixture);
    let error_count = errors
        .iter()
        .filter(|d| d.severity == skillmark_core::model::Severity::Error)
        .count();
    assert_eq!(error_count, 0, "Expected no errors, got: {errors:?}");

    // Lint
    let skill = load_skill(&fixture).expect("Should load valid skill");
    let warnings = lint(&skill);

    // Score
    let config = Config::default();
    let mut all_diags = errors;
    all_diags.extend(warnings);
    let card = score(&all_diags, skill.file_tree.has_scripts, &config);

    assert!(
        card.composite >= 50.0,
        "Expected score >= 50, got {}",
        card.composite
    );
    println!("Score: {}/100 ({:?})", card.composite.round(), card.grade);
}

#[test]
fn test_full_pipeline_rich_source_skill() {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("tests/fixtures/social-source-skill");

    let errors = validate(&fixture);
    let error_count = errors
        .iter()
        .filter(|d| d.severity == skillmark_core::model::Severity::Error)
        .count();
    assert_eq!(error_count, 0, "Expected no errors, got: {errors:?}");

    let skill = load_skill(&fixture).expect("Should load social source skill");
    let warnings = lint(&skill);

    let config = Config::default();
    let mut all_diags = errors;
    all_diags.extend(warnings);
    let card = score(&all_diags, skill.file_tree.has_scripts, &config);

    let discoverability = card
        .categories
        .iter()
        .find(|c| c.name == "Discoverability")
        .expect("Discoverability category must exist");
    assert_eq!(discoverability.score, 100.0);
    assert!(
        card.composite >= 95.0,
        "Expected score >= 95, got {}",
        card.composite
    );
}

#[test]
fn test_security_scan_flags_malicious_skill() {
    use skillmark_core::model::{Category, Severity};

    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("tests/fixtures/malicious-skill");

    let skill = load_skill(&fixture).expect("Should load malicious skill");
    let findings = scan_security(&skill);

    // The bundled script trips multiple Python S-rules.
    assert!(
        findings.iter().any(|d| d.rule_id == "S001"),
        "expected S001 (exec), got: {findings:?}"
    );
    assert!(
        findings.len() >= 3,
        "expected several findings, got: {findings:?}"
    );

    // Every security finding is a Security-category error.
    for d in &findings {
        assert_eq!(
            d.severity,
            Severity::Error,
            "security findings must be errors"
        );
        assert_eq!(d.category, Category::Security);
    }

    // Scoring: the Security category must drop below 100% once findings fire.
    let config = Config::default();
    let mut all_diags = validate(&fixture);
    all_diags.extend(lint(&skill));
    all_diags.extend(findings);
    let card = score(&all_diags, skill.file_tree.has_scripts, &config);

    let security = card
        .categories
        .iter()
        .find(|c| c.name == "Security")
        .expect("Security category must exist");
    assert!(
        security.score < 100.0,
        "Security score should be < 100 for a malicious skill, got {}",
        security.score
    );
}

#[test]
fn test_full_pipeline_missing_skill() {
    let dir = tempfile::TempDir::new().unwrap();
    let empty = dir.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap();

    let errors = validate(&empty);
    assert!(errors.iter().any(|d| d.rule_id == "E001"));
}
