use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run_server_with_input(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_SupabaseMCPServer"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn SupabaseMCPServer binary");

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(input.as_bytes())
            .expect("write input to server stdin");
    }

    child.wait_with_output().expect("wait on server exit")
}

#[test]
fn startup_emits_valid_tool_declarations_json() {
    let output = run_server_with_input("");
    assert!(
        output.status.success(),
        "expected clean exit, stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).expect("stdout is valid UTF-8");
    let parsed: Value = serde_json::from_str(stdout.trim()).expect("stdout is valid JSON");

    let outer = parsed.as_array().expect("top-level JSON is an array");
    assert_eq!(outer.len(), 1);

    let declarations = outer[0]["functionDeclarations"]
        .as_array()
        .expect("functionDeclarations is an array");

    let names: Vec<&str> = declarations
        .iter()
        .map(|d| d["name"].as_str().expect("tool name is string"))
        .collect();

    assert_eq!(
        names,
        vec![
            "First_Entry",
            "Last_Entry",
            "Range_of_Dates",
            "Total_Entries",
            "Total_from_dates",
        ]
    );

    for decl in declarations {
        let description = decl["description"]
            .as_str()
            .expect("description is a string");
        assert!(!description.is_empty());
        assert_eq!(decl["parameters"]["type"], "Object");
    }
}

#[test]
fn total_from_dates_declaration_defines_required_date_params() {
    let output = run_server_with_input("");
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).expect("stdout is valid UTF-8");
    let parsed: Value = serde_json::from_str(stdout.trim()).expect("stdout is valid JSON");
    let declarations = parsed[0]["functionDeclarations"]
        .as_array()
        .expect("functionDeclarations is an array");

    let tool = declarations
        .iter()
        .find(|d| d["name"] == "Total_from_dates")
        .expect("Total_from_dates declaration exists");

    assert!(tool["parameters"]["properties"]["start_date"].is_object());
    assert!(tool["parameters"]["properties"]["end_date"].is_object());
    assert_eq!(
        tool["parameters"]["required"],
        json!(["start_date", "end_date"])
    );
}

#[test]
fn blank_and_whitespace_lines_produce_no_errors() {
    let output = run_server_with_input("\n   \n\t\n");
    assert!(output.status.success());

    let stderr = String::from_utf8(output.stderr).expect("stderr is valid UTF-8");
    assert!(
        stderr.is_empty(),
        "expected empty stderr for blank input, got: {stderr}"
    );
}

#[test]
fn invalid_json_reports_error_and_continues_processing() {
    let output = run_server_with_input("not-json\n\n{still-broken}\n");
    assert!(output.status.success());

    let stderr = String::from_utf8(output.stderr).expect("stderr is valid UTF-8");
    let error_count = stderr
        .lines()
        .filter(|line| line.contains("Server failed to parse incoming data:"))
        .count();
    assert_eq!(
        error_count, 2,
        "expected 2 parse error lines in stderr, got: {stderr}"
    );
}

#[test]
fn json_missing_required_request_fields_reports_parse_error() {
    let output = run_server_with_input("{\"name\":\"First_Entry\"}\n{}\n");
    assert!(output.status.success());

    let stderr = String::from_utf8(output.stderr).expect("stderr is valid UTF-8");
    let error_count = stderr
        .lines()
        .filter(|line| line.contains("Server failed to parse incoming data:"))
        .count();
    assert_eq!(
        error_count, 2,
        "expected 2 parse error lines for incomplete requests, got: {stderr}"
    );
}

#[test]
fn valid_request_without_env_config_reports_error_and_exits_cleanly() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_SupabaseMCPServer"))
        .current_dir(std::env::temp_dir())
        .env_remove("SUPABASE_URL")
        .env_remove("SUPABASE_ANON_KEY")
        .env_remove("SUPABASE_MAIN_TABLE")
        .env_remove("SUPABASE_MAIN_VIEW")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn SupabaseMCPServer binary");

    if let Some(mut stdin) = child.stdin.take() {
        writeln!(stdin, "{{\"name\":\"First_Entry\",\"args\":{{}}}}")
            .expect("write tool request to stdin");
    }

    let output = child.wait_with_output().expect("wait on server exit");
    assert!(output.status.success());

    let stderr = String::from_utf8(output.stderr).expect("stderr is valid UTF-8");
    assert!(
        stderr.contains("Server failed to parse incoming data:"),
        "expected error output when .env/config is absent, got: {stderr}"
    );
}
