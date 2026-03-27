#!/usr/bin/env python3
"""
test_module.py - Test the wdl_rs_parser functionality after building

Run this script to verify the Python module works correctly.
"""

import sys
import traceback

def test_imports():
    """Test that the module can be imported"""
    print("1. Testing imports...")
    try:
        import wdl_rs_parser
        print("   ✓ Successfully imported wdl_rs_parser")
        return wdl_rs_parser
    except ImportError as e:
        print(f"   ✗ Failed to import: {e}")
        print("\n   Make sure to build and install the module first:")
        print("   1. maturin build --release")
        print("   2. pip install target/wheels/wdl_rs_parser-*.whl")
        sys.exit(1)

def test_parser(wdl_rs_parser):
    """Test the parser functionality"""
    print("\n2. Testing Parser...")
    
    code = """
    task hello {
        input: file input_file
        command: echo "test"
        output: file result
    }
    """
    
    try:
        parsed = wdl_rs_parser.PyParser.parse(code)
        assert 'tasks' in parsed
        assert 'workflows' in parsed
        assert 'hello' in parsed['tasks']
        print("   ✓ Parser works correctly")
        print(f"   - Found {len(parsed['tasks'])} task(s)")
        return True
    except Exception as e:
        print(f"   ✗ Parser test failed: {e}")
        traceback.print_exc()
        return False

def test_validator(wdl_rs_parser):
    """Test the validator functionality"""
    print("\n3. Testing Validator...")
    
    # Valid code
    valid_code = """
    task test {
        input: file data
        command: cat ${data}
        output: file result
    }
    """
    
    # Invalid code
    invalid_code = """
    task broken {
        input: file data
        command: echo test
    """  # Missing closing brace
    
    try:
        # Test valid code
        result = wdl_rs_parser.PyValidator.validate(valid_code)
        assert result['is_valid'], "Valid code should return True"
        print("   ✓ Valid code validation works")
        
        # Test invalid code
        result = wdl_rs_parser.PyValidator.validate(invalid_code)
        assert not result['is_valid'], "Invalid code should return False"
        print("   ✓ Invalid code detection works")
        print(f"   - Detected errors: {result['errors']}")
        return True
    except Exception as e:
        print(f"   ✗ Validator test failed: {e}")
        traceback.print_exc()
        return False

def test_analyzer(wdl_rs_parser):
    """Test the analyzer functionality"""
    print("\n4. Testing Analyzer...")
    
    code = """
    task align {
        input: file reads file reference
        command: bwa mem ${reference} ${reads} > out.bam
        output: file bam
    }
    
    task sort {
        input: file bam
        command: samtools sort ${bam} > sorted.bam
        output: file sorted
    }
    
    workflow pipeline {
        call align
        call sort
    }
    """
    
    try:
        # Test analysis
        analysis = wdl_rs_parser.PyAnalyzer.analyze(code)
        assert analysis['task_count'] == 2
        assert analysis['total_inputs'] > 0
        assert analysis['total_outputs'] > 0
        print("   ✓ Analysis works correctly")
        print(f"   - Task count: {analysis['task_count']}")
        print(f"   - Total inputs: {analysis['total_inputs']}")
        print(f"   - Total outputs: {analysis['total_outputs']}")
        
        # Test pattern detection
        patterns = wdl_rs_parser.PyAnalyzer.detect_patterns(code)
        print(f"   - Unused inputs: {len(patterns['unused_inputs'])}")
        print(f"   - Complexity issues: {len(patterns['complexity_issues'])}")
        return True
    except Exception as e:
        print(f"   ✗ Analyzer test failed: {e}")
        traceback.print_exc()
        return False

def test_pretty_print(wdl_rs_parser):
    """Test pretty printing"""
    print("\n5. Testing Pretty Print...")
    
    code = """
    task test {
        input: string name
        command: echo ${name}
        output: file result
    }
    """
    
    try:
        output = wdl_rs_parser.PyParser.parse_pretty(code)
        assert "PARSED AST" in output
        assert "test" in output
        assert "name" in output
        print("   ✓ Pretty print works")
        return True
    except Exception as e:
        print(f"   ✗ Pretty print test failed: {e}")
        traceback.print_exc()
        return False

def main():
    """Run all tests"""
    print("=" * 60)
    print("WDL RS Parser - Module Tests")
    print("=" * 60)
    
    # Import module
    wdl_rs_parser = test_imports()
    
    # Run tests
    results = []
    results.append(test_parser(wdl_rs_parser))
    results.append(test_validator(wdl_rs_parser))
    results.append(test_analyzer(wdl_rs_parser))
    results.append(test_pretty_print(wdl_rs_parser))
    
    # Summary
    print("\n" + "=" * 60)
    passed = sum(results)
    total = len(results)
    
    if passed == total:
        print(f"✓ All {total} tests passed!")
        print("\nThe module is working correctly.")
        print("You can now run the example scripts:")
        print("  python examples/example_1_basic_parsing.py")
        print("  python examples/example_2_validation.py")
        print("  python examples/example_3_analysis.py")
        print("  python examples/example_4_complete_workflow.py")
        return 0
    else:
        print(f"✗ {total - passed} out of {total} tests failed")
        return 1

if __name__ == "__main__":
    sys.exit(main())
