	.file	"layout.bb843778a1c564c3-cgu.0"
	.functype	inline_pair (i32, i32) -> ()
	.functype	old (i32, i32) -> ()
	.functype	three_way (i32, i32) -> ()
	.section	.text.inline_pair,"",@
	.globl	inline_pair
	.type	inline_pair,@function
inline_pair:
	.functype	inline_pair (i32, i32) -> ()
	.local  	i32
	block   	
	block   	
	local.get	1
	i32.load8_u	11
	i32.const	2
	i32.ne  
	br_if   	0
	local.get	1
	i32.load	4
	local.set	2
	local.get	1
	i32.load	0
	local.set	1
	br      	1
.LBB0_2:
	end_block
	i32.const	1
	i32.const	2
	local.get	1
	i32.load	12
	i32.const	-1
	i32.eq  
	i32.select
	local.set	2
.LBB0_3:
	end_block
	local.get	0
	local.get	2
	i32.store	4
	local.get	0
	local.get	1
	i32.store	0
	end_function

	.section	.text.old,"",@
	.globl	old
	.type	old,@function
old:
	.functype	old (i32, i32) -> ()
	.local  	i32
	local.get	0
	local.get	1
	i32.load	4
	i32.const	1
	local.get	1
	i32.load8_u	11
	i32.const	2
	i32.eq  
	local.tee	2
	i32.select
	i32.store	4
	local.get	0
	local.get	1
	i32.load	0
	local.get	1
	local.get	2
	i32.select
	i32.store	0
	end_function

	.section	.text.three_way,"",@
	.globl	three_way
	.type	three_way,@function
three_way:
	.functype	three_way (i32, i32) -> ()
	.local  	i32, i32
	i32.const	2
	local.set	2
	block   	
	block   	
	block   	
	local.get	1
	i32.load8_u	11
	local.tee	3
	i32.const	-2
	i32.add 
	i32.const	1
	local.get	3
	i32.const	1
	i32.gt_u
	i32.select
	i32.const	255
	i32.and 
	br_table 	{0, 2, 1, 0}
.LBB2_1:
	end_block
	local.get	1
	i32.const	12
	i32.add 
	local.set	1
	i32.const	1
	local.set	2
	br      	1
.LBB2_2:
	end_block
	local.get	1
	i32.load	4
	local.set	2
	local.get	1
	i32.load	0
	local.set	1
.LBB2_3:
	end_block
	local.get	0
	local.get	2
	i32.store	4
	local.get	0
	local.get	1
	i32.store	0
	end_function

	.type	WIDTHS,@object
	.section	.rodata.WIDTHS,"",@
	.globl	WIDTHS
WIDTHS:
	.ascii	"\f\f\030\030"
	.size	WIDTHS, 4

	.ident	"rustc version 1.101.0 (4fe83d837 2026-12-22)"
	.section	.custom_section.producers,"",@
	.int8	1
	.int8	12
	.ascii	"processed-by"
	.int8	1
	.int8	5
	.ascii	"rustc"
	.int8	30
	.ascii	"1.101.0 (4fe83d837 2026-12-22)"
	.section	.rodata.WIDTHS,"",@
	.section	.custom_section.target_features,"",@
	.int8	8
	.int8	43
	.int8	11
	.ascii	"bulk-memory"
	.int8	43
	.int8	15
	.ascii	"bulk-memory-opt"
	.int8	43
	.int8	22
	.ascii	"call-indirect-overlong"
	.int8	43
	.int8	10
	.ascii	"multivalue"
	.int8	43
	.int8	15
	.ascii	"mutable-globals"
	.int8	43
	.int8	19
	.ascii	"nontrapping-fptoint"
	.int8	43
	.int8	15
	.ascii	"reference-types"
	.int8	43
	.int8	8
	.ascii	"sign-ext"
	.section	.rodata.WIDTHS,"",@
