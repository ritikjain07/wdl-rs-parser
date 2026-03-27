"""
Example 1: Basic Parsing
Demonstrates how to parse a WDL-like DSL and inspect the structure.
"""

import wdl_rs_parser

# Define a simple workflow in DSL format
wdl_code = """
task align_sequences {
    input: file fasta_file string reference
    command: bwa mem ${reference} ${fasta_file} > aligned.sam
    output: file aligned_sam
}

task sort_bam {
    input: file sam_file
    command: samtools sort ${sam_file} > sorted.bam
    output: file sorted
}

workflow alignment_pipeline {
    call align_sequences
    call sort_bam
}
"""

print("=" * 60)
print("EXAMPLE 1: Basic Parsing")
print("=" * 60)

try:
    # Parse the DSL
    parsed = wdl_rs_parser.PyParser.parse(wdl_code)
    
    print("\n✓ Successfully parsed WDL code")
    print(f"\nParsed structure:")
    print(f"  Tasks: {list(parsed['tasks'].keys())}")
    print(f"  Workflows: {list(parsed['workflows'].keys())}")
    
    # Examine tasks in detail
    print("\nTask Details:")
    for task_name, task_info in parsed['tasks'].items():
        print(f"\n  {task_name}:")
        print(f"    Inputs: {task_info['inputs']}")
        print(f"    Command: {task_info['command']}")
        print(f"    Outputs: {task_info['outputs']}")
    
except Exception as e:
    print(f"✗ Error: {e}")

# Pretty print the parsed structure
print("\n" + "=" * 60)
print("Pretty-printed AST:")
print("=" * 60)
pretty_ast = wdl_rs_parser.PyParser.parse_pretty(wdl_code)
print(pretty_ast)
