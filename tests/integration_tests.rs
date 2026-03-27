//! Integration tests for the WDL RS Parser

use wdl_rs_parser::parser::Parser;
use wdl_rs_parser::validator::Validator;
use wdl_rs_parser::analyzer::Analyzer;

const SIMPLE_TASK: &str = r#"
task hello {
    input: file input_file string name
    command: echo "Hello ${name}" > output.txt
    output: file result
}
"#;

const WORKFLOW_EXAMPLE: &str = r#"
task process {
    input: file data
    command: cat ${data} | sort > sorted.txt
    output: file sorted
}

workflow main {
    call process
}
"#;

const INVALID_INPUT: &str = r#"
task {
    input: file data
    command: echo test
    output: file result
"#;

#[test]
fn test_parse_simple_task() {
    let parser = Parser::new();
    let result = parser.parse(SIMPLE_TASK);
    
    assert!(result.is_ok());
    let ast = result.unwrap();
    assert_eq!(ast.tasks.len(), 1);
    
    if let Some(task) = ast.tasks.get("hello") {
        assert_eq!(task.inputs.len(), 2);
        assert_eq!(task.outputs.len(), 1);
        assert!(task.command.contains("Hello"));
    } else {
        panic!("Task 'hello' not found");
    }
}

#[test]
fn test_parse_workflow() {
    let parser = Parser::new();
    let result = parser.parse(WORKFLOW_EXAMPLE);
    
    assert!(result.is_ok());
    let ast = result.unwrap();
    assert_eq!(ast.tasks.len(), 1);
    assert_eq!(ast.workflows.len(), 1);
}

#[test]
fn test_validate_unbalanced_braces() {
    let validator = Validator::new();
    let result = validator.validate(INVALID_INPUT);
    
    assert!(!result.is_valid);
    assert!(!result.errors.is_empty());
}

#[test]
fn test_validate_valid_input() {
    let validator = Validator::new();
    let result = validator.validate(SIMPLE_TASK);
    
    assert!(result.is_valid);
}

#[test]
fn test_analyze_statistics() {
    let parser = Parser::new();
    let ast = parser.parse(WORKFLOW_EXAMPLE).unwrap();
    
    let analyzer = Analyzer::new();
    let analysis = analyzer.analyze(&ast);
    
    assert_eq!(analysis.task_count, 1);
    assert!(analysis.total_inputs > 0);
    assert!(analysis.total_outputs > 0);
}

#[test]
fn test_detect_unused_inputs() {
    let input = r#"
    task unused_input {
        input: file used_file file unused_file
        command: cat ${used_file} > output.txt
        output: file result
    }
    "#;
    
    let parser = Parser::new();
    let ast = parser.parse(input).unwrap();
    
    let analyzer = Analyzer::new();
    let patterns = analyzer.detect_patterns(&ast);
    
    assert!(!patterns.unused_inputs.is_empty());
}

#[test]
fn test_generate_report() {
    let parser = Parser::new();
    let ast = parser.parse(WORKFLOW_EXAMPLE).unwrap();
    
    let analyzer = Analyzer::new();
    let report = analyzer.generate_report(&ast);
    
    assert!(report.contains("Total Tasks"));
    assert!(report.contains("Total Inputs"));
}
