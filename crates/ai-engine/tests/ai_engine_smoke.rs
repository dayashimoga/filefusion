//! Integration and smoke test suite for `ai-engine` (`FR-AI-001`, `FR-AI-002`, `ADR-009`).

use std::error::Error;
use std::fs;
use std::path::PathBuf;

use ai_engine::{
    AiConsentGate, AiConsentPolicy, AiEngine, AiProvider, AiRequest, AiTaskKind,
    OnnxRuntimeAdapter, OnnxStatus,
};
use file_core::ErrorCode;

#[test]
fn test_default_disabled_policy_rejects_all_requests() -> Result<(), Box<dyn Error>> {
    let engine = AiEngine::new(AiConsentPolicy::Disabled);
    let request = AiRequest {
        task: AiTaskKind::SummarizeDocument,
        provider: AiProvider::LocalHeuristic,
        model_name: "heuristic".to_string(),
        input_text: "Confidential legal contract terms between Party A and Party B.".to_string(),
        consent_token: None,
    };

    let result = engine.summarize_document(&request, 2);
    let Err(err) = result else {
        return Err("Expected error for disabled AI policy, but got Ok".into());
    };
    assert_eq!(err.diagnostic.code, ErrorCode::AiDisabled);
    assert!(err.diagnostic.message.contains("ADR-009"));

    // Verify audit log captured rejection
    let logs = engine.consent_gate().audit_log();
    assert_eq!(logs.len(), 1);
    assert!(!logs[0].approved);
    Ok(())
}

#[test]
fn test_local_only_policy_allows_heuristics_and_blocks_external() -> Result<(), Box<dyn Error>> {
    let engine = AiEngine::new(AiConsentPolicy::LocalOnly);

    // 1. Local heuristic request succeeds
    let local_request = AiRequest {
        task: AiTaskKind::SummarizeDocument,
        provider: AiProvider::LocalHeuristic,
        model_name: "heuristic".to_string(),
        input_text: "FileFusion provides high performance compression. It operates 100% offline. Zero telemetry.".to_string(),
        consent_token: None,
    };
    let local_summary = engine.summarize_document(&local_request, 2)?;
    assert_ne!(local_summary, "");

    // 2. External provider request fails under LocalOnly
    let external_request = AiRequest {
        task: AiTaskKind::SummarizeDocument,
        provider: AiProvider::OpenAiCompatible,
        model_name: "gpt-4o-mini".to_string(),
        input_text: "Confidential internal document.".to_string(),
        consent_token: None,
    };
    let external_result = engine.summarize_document(&external_request, 2);
    let Err(external_err) = external_result else {
        return Err("Expected error for external request under LocalOnly policy".into());
    };
    assert_eq!(external_err.diagnostic.code, ErrorCode::AiConsentRequired);
    Ok(())
}

#[test]
fn test_prompt_per_action_requires_matching_token_and_cost_ceiling() -> Result<(), Box<dyn Error>> {
    let engine = AiEngine::new(AiConsentPolicy::PromptPerAction);
    let payload = "This is a financial quarterly earnings report for Q3 2026.".to_string();

    // 1. Request without token fails
    let req_no_token = AiRequest {
        task: AiTaskKind::SummarizeDocument,
        provider: AiProvider::AnthropicCompatible,
        model_name: "claude-3-haiku".to_string(),
        input_text: payload.clone(),
        consent_token: None,
    };
    let res1 = engine.summarize_document(&req_no_token, 1);
    let Err(err1) = res1 else {
        return Err("Expected error for request missing consent token".into());
    };
    assert_eq!(err1.diagnostic.code, ErrorCode::AiConsentRequired);

    // 2. Generate token with mismatched hash -> fails
    let estimate = AiConsentGate::estimate_cost(
        &AiTaskKind::SummarizeDocument,
        &AiProvider::AnthropicCompatible,
        &payload,
    );
    let mut fake_estimate = estimate.clone();
    fake_estimate.payload_blake3_hash =
        "0000000000000000000000000000000000000000000000000000000000000000".to_string();
    let mismatched_token = AiConsentGate::create_consent_token("user_alice", &fake_estimate, 1.0);

    let req_mismatched = AiRequest {
        task: AiTaskKind::SummarizeDocument,
        provider: AiProvider::AnthropicCompatible,
        model_name: "claude-3-haiku".to_string(),
        input_text: payload.clone(),
        consent_token: Some(mismatched_token),
    };
    let res2 = engine.summarize_document(&req_mismatched, 1);
    let Err(err2) = res2 else {
        return Err("Expected error for mismatched payload hash".into());
    };
    assert_eq!(err2.diagnostic.code, ErrorCode::AiConsentRequired);

    // 3. Generate token with insufficient cost ceiling -> fails
    let low_cap_token = AiConsentGate::create_consent_token("user_alice", &estimate, 0.000_000_1);
    let req_low_cap = AiRequest {
        task: AiTaskKind::SummarizeDocument,
        provider: AiProvider::AnthropicCompatible,
        model_name: "claude-3-haiku".to_string(),
        input_text: payload.clone(),
        consent_token: Some(low_cap_token),
    };
    let res3 = engine.summarize_document(&req_low_cap, 1);
    let Err(err3) = res3 else {
        return Err("Expected error for low spend ceiling".into());
    };
    assert_eq!(err3.diagnostic.code, ErrorCode::AiLimitExceeded);

    // 4. Valid token -> succeeds
    let valid_token = AiConsentGate::create_consent_token("user_alice", &estimate, 0.50);
    let req_valid = AiRequest {
        task: AiTaskKind::SummarizeDocument,
        provider: AiProvider::AnthropicCompatible,
        model_name: "claude-3-haiku".to_string(),
        input_text: payload,
        consent_token: Some(valid_token),
    };
    let res4 = engine.summarize_document(&req_valid, 1);
    assert!(res4.is_ok());
    Ok(())
}

#[test]
fn test_always_allow_with_cap_enforces_limits() -> Result<(), Box<dyn Error>> {
    let policy = AiConsentPolicy::AlwaysAllowWithCap {
        max_daily_spend_usd: 0.05,
        max_tokens_per_request: 50,
    };
    let engine = AiEngine::new(policy);

    // 1. Request exceeding token limit -> fails
    let long_text = "word ".repeat(300); // ~375 tokens
    let req_too_long = AiRequest {
        task: AiTaskKind::SummarizeDocument,
        provider: AiProvider::OpenAiCompatible,
        model_name: "gpt-4o-mini".to_string(),
        input_text: long_text,
        consent_token: None,
    };
    let res_long = engine.summarize_document(&req_too_long, 1);
    let Err(err_long) = res_long else {
        return Err("Expected error for exceeding per-request token limit".into());
    };
    assert_eq!(err_long.diagnostic.code, ErrorCode::AiLimitExceeded);

    // 2. Request within limits -> succeeds
    let short_text = "Brief status update regarding Q4 milestones.".to_string();
    let sample_request = AiRequest {
        task: AiTaskKind::SummarizeDocument,
        provider: AiProvider::OpenAiCompatible,
        model_name: "gpt-4o-mini".to_string(),
        input_text: short_text,
        consent_token: None,
    };
    let outcome = engine.summarize_document(&sample_request, 1);
    assert!(outcome.is_ok());
    Ok(())
}

#[test]
fn test_local_extractive_summarization_heuristics() -> Result<(), Box<dyn Error>> {
    let engine = AiEngine::new(AiConsentPolicy::LocalOnly);
    let document = "
        FileFusion is a high-performance local-first file transformation platform.
        It supports compression and conversion for over 100 document, media, and archive formats.
        The platform enforces zero data loss and cooperative sub-500ms cancellation.
        Unrelated trivial note that should not be prioritized.
        FileFusion delivers superior fidelity and privacy across Windows, Linux, macOS, Android, and iOS.
    ";

    let request = AiRequest {
        task: AiTaskKind::SummarizeDocument,
        provider: AiProvider::LocalHeuristic,
        model_name: "heuristic".to_string(),
        input_text: document.to_string(),
        consent_token: None,
    };

    let summary = engine.summarize_document(&request, 2)?;
    assert_ne!(summary, "");
    assert!(summary.contains("FileFusion"));
    Ok(())
}

#[test]
fn test_smart_filename_suggestion_with_dates_and_headings() -> Result<(), Box<dyn Error>> {
    let engine = AiEngine::new(AiConsentPolicy::LocalOnly);
    let doc_with_date = "
        # Executive Summary of Operations
        Date of filing: 2026-11-29
        This report outlines quarterly infrastructure efficiency gains and bandwidth reductions.
    ";

    let req = AiRequest {
        task: AiTaskKind::SuggestFilename,
        provider: AiProvider::LocalHeuristic,
        model_name: "heuristic".to_string(),
        input_text: doc_with_date.to_string(),
        consent_token: None,
    };

    let filename = engine.suggest_filename(&req, "pdf")?;
    assert_eq!(filename, "2026-11-29_executive-summary-of-operations.pdf");
    Ok(())
}

#[test]
fn test_table_structure_extraction_markdown() -> Result<(), Box<dyn Error>> {
    let engine = AiEngine::new(AiConsentPolicy::LocalOnly);
    let table_text = "
        | Format | Max Ratio | Lossless |
        |---|---|---|
        | PNG | 4.2x | Yes |
        | WebP | 8.1x | No |
        | Zstd | 3.5x | Yes |
    ";

    let req = AiRequest {
        task: AiTaskKind::ExtractTableStructure,
        provider: AiProvider::LocalHeuristic,
        model_name: "heuristic".to_string(),
        input_text: table_text.to_string(),
        consent_token: None,
    };

    let rows = engine.extract_table(&req)?;
    assert_eq!(rows.len(), 4); // Header + 3 data rows
    assert_eq!(rows[0], vec!["Format", "Max Ratio", "Lossless"]);
    assert_eq!(rows[1], vec!["PNG", "4.2x", "Yes"]);
    assert_eq!(rows[2], vec!["WebP", "8.1x", "No"]);
    assert_eq!(rows[3], vec!["Zstd", "3.5x", "Yes"]);
    Ok(())
}

#[test]
fn test_prompt_to_workflow_synthesis_creates_valid_acyclic_dag() -> Result<(), Box<dyn Error>> {
    let engine = AiEngine::new(AiConsentPolicy::LocalOnly);
    let prompt = "Filter all image files over 50mb, scrub camera exif metadata, convert to webp format, and pack into tar.zst archive";

    let req = AiRequest {
        task: AiTaskKind::PromptToWorkflow,
        provider: AiProvider::LocalHeuristic,
        model_name: "heuristic".to_string(),
        input_text: prompt.to_string(),
        consent_token: None,
    };

    let pipeline = engine.prompt_to_workflow(&req)?;
    assert_eq!(pipeline.steps.len(), 4);
    assert_eq!(pipeline.steps[0].action, "filter");
    assert_eq!(pipeline.steps[1].action, "metadata_scrub");
    assert_eq!(pipeline.steps[2].action, "convert");
    assert_eq!(pipeline.steps[3].action, "archive_pack");

    // Verify parents chain forming strict acyclic DAG
    assert_eq!(pipeline.steps[0].parents, Vec::<String>::new());
    assert_eq!(
        pipeline.steps[1].parents,
        vec![pipeline.steps[0].id.clone()]
    );
    assert_eq!(
        pipeline.steps[2].parents,
        vec![pipeline.steps[1].id.clone()]
    );
    assert_eq!(
        pipeline.steps[3].parents,
        vec![pipeline.steps[2].id.clone()]
    );
    Ok(())
}

#[test]
fn test_onnx_runtime_adapter_fallback_and_header_probing() -> Result<(), Box<dyn Error>> {
    let adapter_missing =
        OnnxRuntimeAdapter::new(Some(PathBuf::from("non_existent_model.onnx")), 100_000_000);
    let OnnxStatus::FallbackHeuristic { reason } = adapter_missing.status() else {
        return Err("Expected fallback heuristic for missing model".into());
    };
    assert!(reason.contains("not found"));

    // Test with simulated ONNX ModelProto protobuf file
    let temp_dir = std::env::temp_dir().join(format!("onnx_test_{}", std::process::id()));
    let _ = fs::create_dir_all(&temp_dir);
    let fake_onnx_path = temp_dir.join("test_model.onnx");

    // Write minimal 16-byte protobuf (starting with tag 0x08 for ir_version)
    let fake_onnx_bytes = vec![
        0x08, 0x07, 0x12, 0x08, b'f', b'i', b'l', b'e', b'f', b'u', b's', b'e', 0x00, 0x00, 0x00,
        0x00,
    ];
    fs::write(&fake_onnx_path, fake_onnx_bytes)?;

    let adapter_loaded = OnnxRuntimeAdapter::new(Some(fake_onnx_path.clone()), 10_000_000);
    let OnnxStatus::ModelReady {
        model_id,
        footprint_bytes,
        ..
    } = adapter_loaded.status()
    else {
        return Err("Expected ModelReady for valid fake onnx model".into());
    };
    assert_eq!(model_id, "test_model");
    assert_eq!(*footprint_bytes, 16);

    // Test memory ceiling exceedance
    let adapter_low_mem = OnnxRuntimeAdapter::new(Some(fake_onnx_path), 8); // 8 bytes budget < 16 bytes file
    let OnnxStatus::FallbackHeuristic {
        reason: low_mem_reason,
    } = adapter_low_mem.status()
    else {
        return Err("Expected fallback heuristic when memory budget is exceeded".into());
    };
    assert!(low_mem_reason.contains("exceeds memory budget"));

    let _ = fs::remove_dir_all(temp_dir);
    Ok(())
}

#[test]
fn test_clean_ocr_text_and_table_formatting() -> Result<(), Box<dyn Error>> {
    let engine = AiEngine::new(AiConsentPolicy::LocalOnly);
    let noisy_ocr = "This is a docu-\nment with broken line-\nbreaks and f|le scanner artifacts.\n• First key takeaway\n• Second key takeaway";

    let req = AiRequest {
        task: AiTaskKind::CleanOcrText,
        provider: AiProvider::LocalHeuristic,
        model_name: "heuristic".to_string(),
        input_text: noisy_ocr.to_string(),
        consent_token: None,
    };

    let cleaned = engine.clean_ocr_text(&req)?;
    assert!(cleaned.contains("document with broken linebreaks and file"));

    // Test table formatting helpers
    let table = vec![
        vec!["Format".to_string(), "Ratio".to_string()],
        vec!["PNG".to_string(), "4.2x".to_string()],
        vec!["Zstd, Fast".to_string(), "3.5x".to_string()],
    ];

    let csv_output = ai_engine::format_table_as_csv(&table);
    assert!(csv_output.contains("Format,Ratio"));
    assert!(csv_output.contains("\"Zstd, Fast\",3.5x"));

    let json_output = ai_engine::format_table_as_json(&table);
    assert!(json_output.contains("\"Format\""));
    assert!(json_output.contains("\"PNG\""));

    Ok(())
}
