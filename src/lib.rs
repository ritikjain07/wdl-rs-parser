//! # WDL RS Parser
//!
//! A production-quality parser for a simplified WDL-inspired DSL, exposed to Python via PyO3.
//!
//! This crate demonstrates Rust-Python interoperability with:
//! - Custom parser for structured text format
//! - Comprehensive error handling
//! - Data analysis and validation
//! - Clean Python API via PyO3

pub mod parser;
pub mod validator;
pub mod analyzer;
pub mod errors;

use pyo3::prelude::*;
use crate::parser::Parser;
use crate::validator::Validator;
use crate::analyzer::Analyzer;
use crate::errors::ParseError;

/// Main Python module for the WDL RS Parser
#[pymodule]
fn wdl_rs_parser(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_class::<PyParser>()?;
    m.add_class::<PyValidator>()?;
    m.add_class::<PyAnalyzer>()?;
    m.add_class::<PyParseError>()?;
    
    // Module-level documentation
    m.add("__doc__", "WDL RS Parser - Rust-Python parser for structured DSL")?;
    
    Ok(())
}

/// Python wrapper for the Parser
#[pyclass]
pub struct PyParser;

#[pymethods]
impl PyParser {
    /// Parse a WDL-like DSL string and return the parsed structure
    ///
    /// Args:
    ///     input (str): The DSL string to parse
    ///
    /// Returns:
    ///     dict: Parsed structure with tasks, workflows, etc.
    ///
    /// Raises:
    ///     ParseError: If parsing fails
    #[staticmethod]
    fn parse(input: String) -> PyResult<PyObject> {
        let parser = Parser::new();
        match parser.parse(&input) {
            Ok(ast) => {
                let gil = Python::acquire_gil();
                let py = gil.python();
                Ok(ast.to_python_dict(py))
            }
            Err(e) => Err(PyParseError::new_err(format!("Parse error: {}", e)))
        }
    }

    /// Parse and return pretty-printed output
    #[staticmethod]
    fn parse_pretty(input: String) -> PyResult<String> {
        let parser = Parser::new();
        match parser.parse(&input) {
            Ok(ast) => Ok(ast.pretty_print()),
            Err(e) => Err(PyParseError::new_err(format!("Parse error: {}", e)))
        }
    }
}

/// Python wrapper for the Validator
#[pyclass]
pub struct PyValidator;

#[pymethods]
impl PyValidator {
    /// Validate a DSL string for syntax and semantic correctness
    ///
    /// Args:
    ///     input (str): The DSL string to validate
    ///
    /// Returns:
    ///     dict: Validation result with is_valid flag and errors/warnings
    #[staticmethod]
    fn validate(input: String) -> PyResult<PyObject> {
        let validator = Validator::new();
        let result = validator.validate(&input);
        
        let gil = Python::acquire_gil();
        let py = gil.python();
        
        let dict = pyo3::types::PyDict::new(py);
        dict.set_item("is_valid", result.is_valid)?;
        dict.set_item("errors", result.errors)?;
        dict.set_item("warnings", result.warnings)?;
        
        Ok(dict.into())
    }

    /// Get detailed validation error descriptions
    #[staticmethod]
    fn validate_detailed(input: String) -> PyResult<PyObject> {
        let validator = Validator::new();
        let result = validator.validate_detailed(&input);
        
        let gil = Python::acquire_gil();
        let py = gil.python();
        
        let dict = pyo3::types::PyDict::new(py);
        dict.set_item("is_valid", result.is_valid)?;
        dict.set_item("errors", 
            result.errors.iter()
                .map(|e| format!("{} at position {}", e.message, e.line))
                .collect::<Vec<_>>()
        )?;
        dict.set_item("warnings", result.warnings)?;
        
        Ok(dict.into())
    }
}

/// Python wrapper for the Analyzer
#[pyclass]
pub struct PyAnalyzer;

#[pymethods]
impl PyAnalyzer {
    /// Analyze a parsed structure and return statistics
    ///
    /// Args:
    ///     input (str): The DSL string to analyze
    ///
    /// Returns:
    ///     dict: Analysis results including task count, input/output counts, complexity metrics
    #[staticmethod]
    fn analyze(input: String) -> PyResult<PyObject> {
        let parser = Parser::new();
        match parser.parse(&input) {
            Ok(ast) => {
                let analyzer = Analyzer::new();
                let result = analyzer.analyze(&ast);
                
                let gil = Python::acquire_gil();
                let py = gil.python();
                
                let dict = pyo3::types::PyDict::new(py);
                dict.set_item("task_count", result.task_count)?;
                dict.set_item("total_inputs", result.total_inputs)?;
                dict.set_item("total_outputs", result.total_outputs)?;
                dict.set_item("average_inputs_per_task", result.avg_inputs_per_task)?;
                dict.set_item("tasks", result.tasks)?;
                
                Ok(dict.into())
            }
            Err(e) => Err(PyParseError::new_err(format!("Parse error: {}", e)))
        }
    }

    /// Detect patterns and potential issues in the code
    #[staticmethod]
    fn detect_patterns(input: String) -> PyResult<PyObject> {
        let parser = Parser::new();
        match parser.parse(&input) {
            Ok(ast) => {
                let analyzer = Analyzer::new();
                let patterns = analyzer.detect_patterns(&ast);
                
                let gil = Python::acquire_gil();
                let py = gil.python();
                
                let dict = pyo3::types::PyDict::new(py);
                dict.set_item("unused_inputs", patterns.unused_inputs)?;
                dict.set_item("undeclared_outputs", patterns.undeclared_outputs)?;
                dict.set_item("complexity_issues", patterns.complexity_issues)?;
                
                Ok(dict.into())
            }
            Err(e) => Err(PyParseError::new_err(format!("Parse error: {}", e)))
        }
    }
}

/// Python wrapper for parse errors
#[pyclass]
pub struct PyParseError;

impl PyErr {
    fn from_parse_error(err: ParseError) -> Self {
        PyParseError::new_err(err.to_string())
    }
}
