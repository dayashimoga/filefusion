//! Workspace license compliance audit and Software Bill of Materials (SBOM) generator (`NFR-QA-001`, `ADR-002`, `MOD-RULE-05`).
//!
//! Enforces the two-tier license isolation policy by verifying that all statically linked
//! Rust dependencies in `Cargo.lock` strictly conform to permissive, commercially compatible
//! licenses defined in `deny.toml` and `LICENSES.md` (e.g., MIT, Apache-2.0, BSD, ISC, MPL-2.0, CC0).
//! Rejects copyleft licenses (GPL, AGPL, SSPL) in Tier 1.

#![forbid(unsafe_code)]

use file_core::{ErrorCode, FileFusionError};
use serde::{Deserialize, Serialize};

/// Canonical list of allowed permissive and weak-copyleft licenses per `deny.toml`.
pub const ALLOWED_LICENSES: &[&str] = &[
    "MIT",
    "Apache-2.0",
    "Apache-2.0 WITH LLVM-exception",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Zlib",
    "MPL-2.0",
    "Unicode-3.0",
    "Unicode-DFS-2016",
    "BSL-1.0",
    "CC0-1.0",
    "NCSA",
    "0BSD",
    "Unlicense",
];

/// Known strong copyleft licenses forbidden from static inclusion in Tier 1 crates.
pub const FORBIDDEN_COPYLEFT_LICENSES: &[&str] = &[
    "GPL-1.0", "GPL-2.0", "GPL-3.0", "AGPL-1.0", "AGPL-3.0", "LGPL-2.0", "LGPL-2.1", "LGPL-3.0",
    "SSPL-1.0", "EUPL-1.1", "EUPL-1.2",
];

/// Error variants for license safety and compliance failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LicenseSafetyError {
    /// License expression contains an unapproved or unknown license.
    UnapprovedLicense {
        /// The unapproved license identifier.
        license: String,
        /// Explanation for non-compliance.
        reason: String,
    },
    /// License expression contains a forbidden copyleft license.
    CopyleftContamination {
        /// The forbidden copyleft license identifier.
        license: String,
    },
    /// Malformed or unparseable license expression.
    InvalidExpression {
        /// The raw expression string.
        expression: String,
        /// Parser error reason.
        reason: String,
    },
}

impl std::fmt::Display for LicenseSafetyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnapprovedLicense { license, reason } => {
                write!(f, "unapproved license `{license}`: {reason}")
            }
            Self::CopyleftContamination { license } => {
                write!(
                    f,
                    "forbidden copyleft license `{license}` detected in Tier 1"
                )
            }
            Self::InvalidExpression { expression, reason } => {
                write!(f, "invalid license expression `{expression}`: {reason}")
            }
        }
    }
}

impl std::error::Error for LicenseSafetyError {}

impl From<LicenseSafetyError> for FileFusionError {
    fn from(err: LicenseSafetyError) -> Self {
        match err {
            LicenseSafetyError::CopyleftContamination { license } => FileFusionError::new(
                ErrorCode::FmtUnsupported,
                format!("Tier 1 copyleft contamination: forbidden license `{license}`"),
            )
            .with_remediation(
                "Replace dependency or isolate out-of-process via Tier 2 IsolatedProcessRunner.",
            ),
            LicenseSafetyError::UnapprovedLicense { license, reason } => FileFusionError::new(
                ErrorCode::FmtUnsupported,
                format!("license compliance violation `{license}`: {reason}"),
            )
            .with_remediation("Audit crate in LICENSES.md and verify deny.toml allowlist."),
            LicenseSafetyError::InvalidExpression { expression, reason } => FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("malformed license expression `{expression}`: {reason}"),
            ),
        }
    }
}

/// A structured record representing a workspace or third-party dependency package.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageLicenseRecord {
    /// Package name.
    pub name: String,
    /// Package semantic version.
    pub version: String,
    /// Declared SPDX license expression.
    pub license: String,
    /// Whether this package is an internal workspace crate.
    pub is_workspace: bool,
    /// Package URL (purl) per specification.
    pub purl: String,
    /// Source repository URL if available.
    pub repository: Option<String>,
    /// Authors or contributors if available.
    pub authors: Vec<String>,
}

impl PackageLicenseRecord {
    /// Creates a new package record with automatically formatted purl.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        version: impl Into<String>,
        license: impl Into<String>,
        is_workspace: bool,
    ) -> Self {
        let n = name.into();
        let v = version.into();
        let purl = format!("pkg:cargo/{n}@{v}");
        Self {
            name: n,
            version: v,
            license: license.into(),
            is_workspace,
            purl,
            repository: None,
            authors: Vec::new(),
        }
    }
}

/// Summary report of a workspace license audit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicenseAuditReport {
    /// Total packages audited.
    pub total_packages: usize,
    /// Number of distinct license expressions observed.
    pub distinct_licenses: usize,
    /// List of packages failing the license policy.
    pub unapproved_packages: Vec<PackageLicenseRecord>,
    /// Whether the entire dependency graph is 100% compliant.
    pub is_compliant: bool,
}

/// Tokenizer token for SPDX boolean license expressions.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    OpenParen,
    CloseParen,
    Or,
    And,
    Ident(String),
}

fn tokenize_license_expr(expr: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = expr.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i = i.saturating_add(1);
            continue;
        }
        if c == '(' {
            tokens.push(Token::OpenParen);
            i = i.saturating_add(1);
            continue;
        }
        if c == ')' {
            tokens.push(Token::CloseParen);
            i = i.saturating_add(1);
            continue;
        }
        if c == '/' {
            tokens.push(Token::Or);
            i = i.saturating_add(1);
            continue;
        }

        // Collect identifier
        let start = i;
        while i < chars.len()
            && !chars[i].is_whitespace()
            && chars[i] != '('
            && chars[i] != ')'
            && chars[i] != '/'
        {
            i = i.saturating_add(1);
        }
        let word: String = chars[start..i].iter().collect();
        if word.eq_ignore_ascii_case("OR") {
            tokens.push(Token::Or);
        } else if word.eq_ignore_ascii_case("AND") {
            tokens.push(Token::And);
        } else {
            // Check for compound "WITH LLVM-exception"
            tokens.push(Token::Ident(word));
        }
    }

    // Collapse compound "Apache-2.0 WITH LLVM-exception"
    let mut collapsed = Vec::new();
    let mut j = 0;
    while j < tokens.len() {
        if j + 2 < tokens.len() {
            if let (Token::Ident(p1), Token::Ident(p2), Token::Ident(p3)) =
                (&tokens[j], &tokens[j + 1], &tokens[j + 2])
            {
                if p1 == "Apache-2.0" && p2.eq_ignore_ascii_case("WITH") && p3 == "LLVM-exception" {
                    collapsed.push(Token::Ident("Apache-2.0 WITH LLVM-exception".to_string()));
                    j = j.saturating_add(3);
                    continue;
                }
            }
        }
        collapsed.push(tokens[j].clone());
        j = j.saturating_add(1);
    }

    collapsed
}

struct LicenseParser<'a> {
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> LicenseParser<'a> {
    fn new(tokens: &'a [Token]) -> Self {
        Self { tokens, pos: 0 }
    }

    fn parse_or(&mut self) -> Result<bool, LicenseSafetyError> {
        let mut left = self.parse_and()?;
        while self.pos < self.tokens.len() && self.tokens[self.pos] == Token::Or {
            self.pos = self.pos.saturating_add(1);
            let right = self.parse_and()?;
            left = left || right;
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<bool, LicenseSafetyError> {
        let mut left = self.parse_primary()?;
        while self.pos < self.tokens.len() && self.tokens[self.pos] == Token::And {
            self.pos = self.pos.saturating_add(1);
            let right = self.parse_primary()?;
            left = left && right;
        }
        Ok(left)
    }

    fn parse_primary(&mut self) -> Result<bool, LicenseSafetyError> {
        if self.pos >= self.tokens.len() {
            return Err(LicenseSafetyError::InvalidExpression {
                expression: String::new(),
                reason: "unexpected end of expression".to_string(),
            });
        }
        match &self.tokens[self.pos] {
            Token::OpenParen => {
                self.pos = self.pos.saturating_add(1);
                let res = self.parse_or()?;
                if self.pos < self.tokens.len() && self.tokens[self.pos] == Token::CloseParen {
                    self.pos = self.pos.saturating_add(1);
                }
                Ok(res)
            }
            Token::Ident(id) => {
                let identifier = id.clone();
                self.pos = self.pos.saturating_add(1);

                // Check copyleft contamination first
                for forbidden in FORBIDDEN_COPYLEFT_LICENSES {
                    if identifier.eq_ignore_ascii_case(forbidden) {
                        return Err(LicenseSafetyError::CopyleftContamination {
                            license: identifier,
                        });
                    }
                }

                // Check allowed list
                for allowed in ALLOWED_LICENSES {
                    if identifier.eq_ignore_ascii_case(allowed) {
                        return Ok(true);
                    }
                }

                Ok(false)
            }
            Token::CloseParen | Token::Or | Token::And => {
                Err(LicenseSafetyError::InvalidExpression {
                    expression: format!("{:?}", self.tokens[self.pos]),
                    reason: "unexpected operator in primary position".to_string(),
                })
            }
        }
    }
}

/// Evaluates a declared SPDX license expression against the allowed permissive licenses.
///
/// # Errors
/// Returns [`LicenseSafetyError`] if the expression is unapproved, unparseable, or contains
/// a forbidden copyleft license.
pub fn validate_license_expression(expr: &str) -> Result<(), LicenseSafetyError> {
    let trimmed = expr.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("UNKNOWN") {
        return Err(LicenseSafetyError::UnapprovedLicense {
            license: trimmed.to_string(),
            reason: "empty or unknown license declared".to_string(),
        });
    }

    let tokens = tokenize_license_expr(trimmed);
    if tokens.is_empty() {
        return Err(LicenseSafetyError::InvalidExpression {
            expression: trimmed.to_string(),
            reason: "expression tokenized to empty list".to_string(),
        });
    }

    let mut parser = LicenseParser::new(&tokens);
    let is_allowed = parser.parse_or()?;
    if is_allowed {
        Ok(())
    } else {
        Err(LicenseSafetyError::UnapprovedLicense {
            license: trimmed.to_string(),
            reason: "does not satisfy any approved license disjunct in deny.toml".to_string(),
        })
    }
}

/// Audits a collection of package license records against the project policy.
#[must_use]
pub fn audit_packages(packages: &[PackageLicenseRecord]) -> LicenseAuditReport {
    let mut unapproved = Vec::new();
    let mut distinct_licenses = std::collections::BTreeSet::new();

    for pkg in packages {
        distinct_licenses.insert(pkg.license.clone());
        if validate_license_expression(&pkg.license).is_err() {
            unapproved.push(pkg.clone());
        }
    }

    let is_compliant = unapproved.is_empty();
    LicenseAuditReport {
        total_packages: packages.len(),
        distinct_licenses: distinct_licenses.len(),
        unapproved_packages: unapproved,
        is_compliant,
    }
}

/// Generates a standard `CycloneDX` v1.5 JSON Software Bill of Materials (SBOM) model.
#[must_use]
pub fn generate_cyclonedx_sbom(
    packages: &[PackageLicenseRecord],
    serial_uuid: &str,
    timestamp: &str,
) -> serde_json::Value {
    let components: Vec<serde_json::Value> = packages
        .iter()
        .map(|pkg| {
            let mut comp = serde_json::json!({
                "type": if pkg.is_workspace { "application" } else { "library" },
                "name": pkg.name,
                "version": pkg.version,
                "purl": pkg.purl,
                "licenses": [
                    {
                        "expression": pkg.license
                    }
                ]
            });
            if let Some(repo) = &pkg.repository {
                comp["externalReferences"] = serde_json::json!([
                    {
                        "type": "vcs",
                        "url": repo
                    }
                ]);
            }
            comp
        })
        .collect();

    serde_json::json!({
        "$schema": "http://cyclonedx.org/schema/bom-1.5.json",
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "serialNumber": format!("urn:uuid:{serial_uuid}"),
        "version": 1,
        "metadata": {
            "timestamp": timestamp,
            "tools": [
                {
                    "vendor": "FileFusion",
                    "name": "filefusion-sbom",
                    "version": "0.1.0-alpha.1"
                }
            ],
            "component": {
                "type": "application",
                "name": "filefusion",
                "version": "0.1.0-alpha.1",
                "description": "Universal File Intelligence, Transformation & Optimization Platform",
                "licenses": [
                    {
                        "expression": "Apache-2.0 OR MIT"
                    }
                ]
            }
        },
        "components": components
    })
}

/// Generates a standard SPDX v2.3 JSON Software Bill of Materials (SBOM) model.
#[must_use]
pub fn generate_spdx_sbom(packages: &[PackageLicenseRecord], timestamp: &str) -> serde_json::Value {
    let mut spdx_packages: Vec<serde_json::Value> = Vec::new();

    // Root application package
    spdx_packages.push(serde_json::json!({
        "name": "filefusion",
        "SPDXID": "SPDXRef-Package-filefusion",
        "versionInfo": "0.1.0-alpha.1",
        "downloadLocation": "https://github.com/dayashimoga/filefusion",
        "filesAnalyzed": false,
        "licenseConcluded": "Apache-2.0 OR MIT",
        "licenseDeclared": "Apache-2.0 OR MIT",
        "copyrightText": "Copyright 2026 FileFusion Contributors"
    }));

    for pkg in packages {
        let safe_id = format!(
            "SPDXRef-Package-{}-{}",
            pkg.name.replace('_', "-"),
            pkg.version.replace('.', "-")
        );
        let download = pkg
            .repository
            .clone()
            .unwrap_or_else(|| format!("https://crates.io/crates/{}", pkg.name));

        spdx_packages.push(serde_json::json!({
            "name": pkg.name,
            "SPDXID": safe_id,
            "versionInfo": pkg.version,
            "downloadLocation": download,
            "filesAnalyzed": false,
            "licenseConcluded": pkg.license,
            "licenseDeclared": pkg.license,
            "copyrightText": "NOASSERTION",
            "externalRefs": [
                {
                    "referenceCategory": "PACKAGE-MANAGER",
                    "referenceType": "purl",
                    "referenceLocator": pkg.purl
                }
            ]
        }));
    }

    serde_json::json!({
        "spdxVersion": "SPDX-2.3",
        "dataLicense": "CC0-1.0",
        "SPDXID": "SPDXRef-DOCUMENT",
        "name": "filefusion-0.1.0-alpha.1",
        "documentNamespace": "https://github.com/dayashimoga/filefusion/spdx/0.1.0-alpha.1",
        "creationInfo": {
            "creators": [
                "Tool: filefusion-sbom-0.1.0-alpha.1"
            ],
            "created": timestamp
        },
        "packages": spdx_packages
    })
}
