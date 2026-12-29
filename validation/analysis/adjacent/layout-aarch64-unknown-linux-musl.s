	.file	"layout.bb843778a1c564c3-cgu.0"
	.section	.text.inline_pair,"ax",@progbits
	.globl	inline_pair
	.p2align	2
	.type	inline_pair,@function
inline_pair:
	.cfi_startproc
	ldrb	w8, [x0, #15]
	cmp	w8, #2
	b.ne	.LBB0_2
	ldp	x8, x1, [x0, #16]
	mov	x0, x8
	ret
.LBB0_2:
	ldr	x8, [x0, #16]
	cmn	x8, #1
	mov	w8, #1
	cinc	x1, x8, ne
	ret
.Lfunc_end0:
	.size	inline_pair, .Lfunc_end0-inline_pair
	.cfi_endproc

	.section	.text.old,"ax",@progbits
	.globl	old
	.p2align	2
	.type	old,@function
old:
	.cfi_startproc
	ldr	w8, [x0]
	mov	x9, x0
	ldr	x10, [x0, #16]
	ldr	x11, [x9, #8]!
	cmp	w8, #0
	csinc	x1, x10, xzr, ne
	csel	x0, x11, x9, ne
	ret
.Lfunc_end1:
	.size	old, .Lfunc_end1-old
	.cfi_endproc

	.section	.text.three_way,"ax",@progbits
	.globl	three_way
	.p2align	2
	.type	three_way,@function
three_way:
	.cfi_startproc
	ldrb	w8, [x0, #15]
	sub	w9, w8, #2
	cmp	w8, #1
	csinc	w8, w9, wzr, hi
	ands	w8, w8, #0xff
	b.eq	.LBB2_3
	cmp	w8, #1
	b.ne	.LBB2_4
	mov	w1, #2
	ret
.LBB2_3:
	add	x0, x0, #16
	mov	w1, #1
	ret
.LBB2_4:
	ldp	x8, x1, [x0, #16]
	mov	x0, x8
	ret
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
