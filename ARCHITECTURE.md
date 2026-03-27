# Architecture and Design Decisions

## Overview

The **WDL RS Parser** project uses a modular architecture with clear separation of concerns between parsing, validation, and analysis. This document explains the design decisions and how components interact.

---

## System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                         Python API (PyO3)                       │
│  PyParser | PyValidator | PyAnalyzer | PyParseError             │
└────────────────┬────────────────────────┬───────────────────────┘
                 │                        │
                 ▼                        ▼
        ┌──────────────┐         ┌──────────────────┐
        │    Parser    │         │    Validator     │
        │  - Tokenize  │         │  - Syntax Check  │
        │  - Parse     │         │  - Semantic Chk  │
        │  - Generate  │         │  - Error Report  │
        └──────┬───────┘         └────────┬─────────┘
               │                          │
               ▼                          ▼
        ┌──────────────────────────────────────────┐
        │  AST (Abstract Syntax Tree)              │
        │  - Tasks (name, inputs, cmd, outputs)   │
        │  - Workflows (name, task calls)         │
        └─────────────────────┬────────────────────┘
                              │
                              ▼
                      ┌──────────────┐
                      │   Analyzer   │
                      │ - Statistics │
                      │ - Patterns   │
                      │ - Report Gen │
                      └──────────────┘
                              │
                              ▼
                      Error Types (.errors)
```

---

## Component Details

### 1. **Parser Module** (`src/parser.rs`)

**Responsibility**: Convert DSL text → AST

**Key Concepts**:
- **Regex-based tokenization**: Uses compiled regex patterns for efficiency
- **Block extraction**: Handles nested braces to extract complete blocks
- **AST generation**: Builds structured representation of code

**Data Flow**:
```
Input String
    ↓
Clean (remove comments)
    ↓
Regex Pattern Matching
    ↓
Block Extraction
    ↓
Task/Workflow Parsing
    ↓
AST Generation
    ↓
Python Dictionary
```

**Key Structures**:
```rust
pub struct Task {
    pub name: String,
    pub inputs: Vec<(String, String)>,  // (name, type)
    pub command: String,
    pub outputs: Vec<(String, String)>, // (name, type)
}

pub struct AST {
    pub tasks: HashMap<String, Task>,
    pub workflows: HashMap<String, Workflow>,
}
```

**Design Decisions**:
- ✅ **Regex-based** rather than hand-written lexer: Simpler, faster for simple DSL
- ✅ **HashMap storage**: O(1) lookup by task name
- ✅ **Tuple storage for in/out**: Maintains order and pairing

**Performance**: O(n) where n = input size

### 2. **Validator Module** (`src/validator.rs`)

**Responsibility**: Check syntax and semantic correctness

**Validation Categories**:

1. **Syntax Validation**
   - Balanced braces
   - Valid identifiers
   - Proper structure

2. **Semantic Validation**
   - Undefined variable usage
   - Missing required sections
   - Type consistency (future)

**Key Structures**:
```rust
pub struct ValidationError {
    pub message: String,
    pub line: usize,           // For detailed error reporting
}

pub struct ValidationResult {
    pub is_valid: bool,
    pub errors: Vec<String>,   // Critical issues
    pub warnings: Vec<String>, // Best practice violations
}
```

**Two-Level Validation**:
```rust
// Simple validation
validate() -> ValidationResult  // Basic checks, no line numbers

// Detailed validation  
validate_detailed() -> DetailedValidationResult  // With line tracking
```

**Design Decisions**:
- ✅ **Separate error/warning tracks**: Allows soft errors (warnings)
- ✅ **Line number tracking**: Helps users locate issues
- ✅ **Early return on critical errors**: Fails fast

**Performance**: O(n) with regex matching; minimal allocations

### 3. **Analyzer Module** (`src/analyzer.rs`)

**Responsibility**: Extract insights and detect patterns

**Two Analysis Types**:

1. **Statistics** (`analyze()`)
   - Task count
   - Input/output counts
   - Per-task metrics
   - Complexity scoring

2. **Pattern Detection** (`detect_patterns()`)
   - Unused inputs
   - Undeclared outputs
   - High-complexity tasks

**Complexity Score Calculation**:
```
score = base_inputs 
      + base_outputs 
      + (command_length / 50)  // Normalize
      + pipe_count              // Each pipe adds complexity
      + conditional_bonus       // if/&&/|| adds 1.0
```

**Design Decisions**:
- ✅ **Separate analysis concerns**: Stats vs. patterns
- ✅ **Heuristic-based complexity**: Simple but meaningful
- ✅ **Unused input detection**: Command string scanning

**Performance**: O(n + m) where m = task count

### 4. **PyO3 Bindings** (`src/lib.rs`)

**Responsibility**: Map Rust functionality to Python API

**Binding Strategy**:
```
Rust Module          PyO3 Wrapper    Python Class
────────────────    ─────────────    ─────────────
Parser              PyParser         wdl_rs_parser.PyParser
parse() method  →   parse() method → .parse()
```

**Key Design Decisions**:

1. **Static Methods**: All Python methods are `@staticmethod`
   - Pros: Simpler API, no state management
   - Cons: Can't reuse parser instances (but parsing is fast)

2. **Dict Return Types**: Use `PyDict` for structured returns
   - Pros: Pythonic, easy to inspect in REPL
   - Cons: Slightly slower than custom Python classes

3. **Exception Mapping**: Custom `PyParseError` exception
   ```rust
   Err(ParseError) → PyParseError (Python-side catchable)
   ```

4. **GIL Management**: Use `Python::acquire_gil()` carefully
   - Only when needed for dictionary creation
   - Released automatically after scope

---

## Data Flow Examples

### Example 1: Parse → Validate → Analyze
```
WDL Code String
    │
    ├─→ PyParser.parse()
    │       └─→ Parser::parse()
    │           └─→ AST
    │
    ├─→ PyValidator.validate()
    │       └─→ Validator::validate()
    │           └─→ ValidationResult
    │
    └─→ PyAnalyzer.analyze()
            └─→ Analyzer::analyze()
                └─→ AnalysisResult
```

### Example 2: Error Handling Flow
```
Invalid DSL
    │
    ├─→ Parser error detected
    │   └─→ Err(ParseError)
    │       └─→ PyParseError (PyO3 conversion)
    │           └─→ Python Exception (raise)
    │
    └─→ Python try/except catches it
```

---

## Type Mappings (Rust → Python)

| Rust Type | Python Type | Example |
|-----------|------------|---------|
| `String` | `str` | `"hello"` |
| `usize` | `int` | `42` |
| `f64` | `float` | `3.14` |
| `Vec<T>` | `list` | `[1, 2, 3]` |
| `HashMap<K,V>` | `dict` | `{"key": "value"}` |
| `(T, U)` | `tuple` | `("a", "b")` |
| `Result<T, E>` | `raise E` | Exception |

---

## Error Handling Strategy

### Rust-Side Error Propagation
```rust
fn parse(input: &str) -> Result<AST, ParseError> {
    // ... parsing logic ...
    if error_condition {
        return Err(ParseError::new("message"));
    }
    Ok(ast)
}
```

### Python-Side Exception Handling
```python
try:
    parsed = PyParser.parse(invalid_wdl)
except Exception as e:
    print(f"Parse error: {e}")
```

### Custom Error Type Benefits
- ✅ Specific error type on Rust side
- ✅ Catchable in Python
- ✅ Custom error context preserved

---

## Extensibility Points

### Adding a New Validator
1. Add method to `Validator` struct
2. Add corresponding Python wrapper in `lib.rs`
3. Errors automatically propagate to Python

**Example**:
```rust
impl Validator {
    pub fn check_naming_convention(&self, ast: &AST) -> Result<(), ParseError> {
        // Check if all task names are lowercase
    }
}
```

### Adding Performance Optimization
1. Implement in Rust using same interfaces
2. No Python changes needed
3. Transparent upgrade

**Example**: Replace regex with hand-written lexer

---

## Performance Characteristics

| Operation | Time | Space | Notes |
|-----------|------|-------|-------|
| Parse | O(n) | O(m) | n=input size, m=task count |
| Validate | O(n) | O(1) | Streaming validation |
| Analyze | O(m) | O(m) | m=task count |
| Total | O(n+m) | O(m) | Usually dominated by parsing |

**Benchmarks** (approximate, on 2019 MacBook Pro):
- Simple task: ~100 μs
- Complex workflow (10 tasks): ~1 ms
- Large input (1000s of vars): ~10 ms

---

## Design Patterns Used

### 1. **Builder Pattern** (Implicit in parsing)
```
Parser creation → Configure (done) → parse() → Result
```

### 2. **Facade Pattern** (PyO3 layer)
```
Complex Rust internals → Simple Python API
```

### 3. **Strategy Pattern** (Validation)
```
Different validators composed in Validator struct
```

### 4. **Template Method Pattern** (Analysis)
```
analyze() → calls helper methods (complexity_score, etc.)
```

---

## Testing Strategy

### Unit Tests (Rust)
```rust
#[test]
fn test_parse_simple_task() {
    let parser = Parser::new();
    let result = parser.parse(input);
    assert!(result.is_ok());
}
```

### Integration Tests (Rust)
```rust
#[test]
fn test_parse_workflow() {
    // Tests interaction between modules
    let ast = parser.parse(input).unwrap();
    let analysis = analyzer.analyze(&ast);
}
```

### Python Tests
```python
# After installation
parsed = wdl_rs_parser.PyParser.parse(code)
assert 'tasks' in parsed
```

---

## Security Considerations

### Input Validation
- ✅ All Rust code validates input bounds
- ✅ Regex prevents ReDoS attacks (simple patterns)
- ✅ No unsafe code blocks used

### Memory Safety
- ✅ Rust's ownership system prevents buffer overflows
- ✅ No C FFI used, so no C library vulnerabilities
- ✅ All allocations tracked by Rust runtime

### DoS Prevention
- ✅ Parsing is linear time - no exponential blow-up
- ✅ Regex patterns are bounded
- ⚠️ Very large inputs could cause memory growth (expected)

---

## Future Architecture Improvements

1. **Streaming Parser**: Parse larger files without loading all in memory
2. **Incremental Validation**: Check validity on-the-fly
3. **LSP Integration**: Language Server Protocol support
4. **Parallel Analysis**: Analyze tasks in parallel (rayon)
5. **Custom Python Classes**: Instead of dicts, return typed objects

---

## References

- [PyO3 Documentation](https://pyo3.rs)
- [Rust Book](https://doc.rust-lang.org/book/)
- [WDL Specification](https://github.com/openwdl/wdl)
- [Design Patterns in Rust](https://rust-lang.github.io/api-guidelines/)
