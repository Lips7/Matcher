	.att_syntax
	.file	"layout.bb843778a1c564c3-cgu.0"
	.section	.text.inline_pair,"ax",@progbits
	.globl	inline_pair
	.prefalign	4, .Lfunc_end0, nop
	.type	inline_pair,@function
inline_pair:
	.cfi_startproc
	movq	%rdi, %rax
	cmpb	$2, 15(%rdi)
	jne	.LBB0_2
	movq	24(%rax), %rdx
	movq	16(%rax), %rax
	retq
.LBB0_2:
	xorl	%edx, %edx
	cmpq	$-1, 16(%rax)
	setne	%dl
	incq	%rdx
	retq
.Lfunc_end0:
	.size	inline_pair, .Lfunc_end0-inline_pair
	.cfi_endproc

	.section	.text.old,"ax",@progbits
	.globl	old
	.prefalign	4, .Lfunc_end1, nop
	.type	old,@function
old:
	.cfi_startproc
	movq	%rdi, %rax
	cmpb	$0, (%rdi)
	je	.LBB1_1
	movq	16(%rax), %rdx
	movq	8(%rax), %rax
	retq
.LBB1_1:
	addq	$8, %rax
	movl	$1, %edx
	retq
.Lfunc_end1:
	.size	old, .Lfunc_end1-old
	.cfi_endproc

	.section	.text.three_way,"ax",@progbits
	.globl	three_way
	.prefalign	4, .Lfunc_end2, nop
	.type	three_way,@function
three_way:
	.cfi_startproc
	movq	%rdi, %rax
	movzbl	15(%rdi), %ecx
	subb	$2, %cl
	movzbl	%cl, %edx
	movl	$1, %ecx
	cmovael	%edx, %ecx
	testb	%cl, %cl
	je	.LBB2_4
	movzbl	%cl, %ecx
	movl	$2, %edx
	cmpl	$1, %ecx
	je	.LBB2_3
	movq	24(%rax), %rdx
	movq	16(%rax), %rax
.LBB2_3:
	retq
.LBB2_4:
	addq	$16, %rax
	movl	$1, %edx
	retq
.Lfunc_end2:
	.size	three_way, .Lfunc_end2-three_way
	.cfi_endproc

	.type	WIDTHS,@object
	.section	.rodata.WIDTHS,"a",@progbits
	.globl	WIDTHS
WIDTHS:
	.ascii	"\020\030  "
	.size	WIDTHS, 4

	.ident	"rustc version 1.101.0 (4fe83d837 2026-12-22)"
	.section	".note.GNU-stack","",@progbits
