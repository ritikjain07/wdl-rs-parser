"""
Example 4: Complete Bioinformatics Workflow
A realistic example of parsing a complete bioinformatics pipeline.
"""

import wdl_rs_parser
import json

print("=" * 70)
print("EXAMPLE 4: Complete Bioinformatics Workflow")
print("=" * 70)

# Realistic bioinformatics pipeline
bioinformatics_workflow = """
task quality_control {
    input: file raw_reads file reference
    command: fastqc ${raw_reads} && bwa index ${reference}
    output: file qc_report file indexed_ref
}

task alignment {
    input: file reads file reference string sample_id
    command: bwa mem -t 8 ${reference} ${reads} | samtools view -b - > ${sample_id}.bam
    output: file bam_file
}

task mark_duplicates {
    input: file bam_file
    command: picard MarkDuplicates I=${bam_file} O=marked.bam M=metrics.txt REMOVE_DUPLICATES=true
    output: file dedup_bam file dup_metrics
}

task base_quality_score_recalibration {
    input: file bam_file file reference
    command: gatk BaseRecalibrator -I ${bam_file} -R ${reference} -O recal_data.table
    output: file recal_table
}

task haplotype_calling {
    input: file bam_file file reference
    command: gatk HaplotypeCaller -I ${bam_file} -R ${reference} -O variants.vcf
    output: file vcf_file
}

workflow wgs_pipeline {
    call quality_control
    call alignment
    call mark_duplicates
    call base_quality_score_recalibration
    call haplotype_calling
}
"""

print("\n1. Parsing the workflow...")
print("-" * 70)

try:
    parsed = wdl_rs_parser.PyParser.parse(bioinformatics_workflow)
    print("✓ Successfully parsed workflow")
    
    # Validate
    validation = wdl_rs_parser.PyValidator.validate(bioinformatics_workflow)
    print(f"✓ Validation: {validation['is_valid']}")
    
    # Analyze
    analysis = wdl_rs_parser.PyAnalyzer.analyze(bioinformatics_workflow)
    
    print(f"\n2. Workflow Statistics")
    print("-" * 70)
    print(f"Number of tasks: {analysis['task_count']}")
    print(f"Total inputs: {analysis['total_inputs']}")
    print(f"Total outputs: {analysis['total_outputs']}")
    print(f"Average inputs per task: {analysis['average_inputs_per_task']:.2f}")
    
    print(f"\n3. Task Execution Plan")
    print("-" * 70)
    print("Tasks to execute (in order):")
    for i, task in enumerate(analysis['tasks'], 1):
        print(f"\n  {i}. {task['name']}")
        print(f"     - Inputs: {task['input_count']}")
        print(f"     - Outputs: {task['output_count']}")
        print(f"     - Complexity: {task['complexity_score']:.2f}/10")
    
    # Detect issues
    patterns = wdl_rs_parser.PyAnalyzer.detect_patterns(bioinformatics_workflow)
    
    print(f"\n4. Quality Assurance")
    print("-" * 70)
    if not patterns['unused_inputs']:
        print("✓ No unused inputs detected")
    else:
        print(f"⚠ Unused inputs: {patterns['unused_inputs']}")
    
    if not patterns['undeclared_outputs']:
        print("✓ No undeclared outputs detected")
    else:
        print(f"⚠ Undeclared outputs: {patterns['undeclared_outputs']}")
    
    if not patterns['complexity_issues']:
        print("✓ No high-complexity tasks detected")
    else:
        print(f"⚠ Complexity issues: {patterns['complexity_issues']}")
    
    print(f"\n5. Task Details")
    print("-" * 70)
    for task_name, task_info in parsed['tasks'].items():
        print(f"\n  {task_name}:")
        print(f"    Inputs: {task_info['inputs']}")
        print(f"    Command: {task_info['command'][:60]}...")
        print(f"    Outputs: {task_info['outputs']}")
    
    print("\n" + "=" * 70)
    print("Pipeline analysis complete!")
    print("=" * 70)
    
except Exception as e:
    print(f"✗ Error: {e}")
    import traceback
    traceback.print_exc()
