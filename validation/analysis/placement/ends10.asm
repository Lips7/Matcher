
/workspace/scratch/batchlab/profile-on-ends10:     file format elf64-x86-64


Disassembly of section .text:

0000000000466ae0 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_>:
  466ae0:	push   rbp
  466ae1:	push   r15
  466ae3:	push   r14
  466ae5:	push   r13
  466ae7:	push   r12
  466ae9:	push   rbx
  466aea:	sub    rsp,0x48
  466aee:	xor    eax,eax
  466af0:	test   r8,r8
  466af3:	je     466cce <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x1ee>
  466af9:	mov    r14,r9
  466afc:	mov    r12,rcx
  466aff:	lea    r15,[rcx+r8*1]
  466b03:	mov    r13,QWORD PTR [rdi+0x8]
  466b07:	mov    r11,QWORD PTR [rdi+0x10]
  466b0b:	mov    rax,QWORD PTR [rdi+0x28]
  466b0f:	mov    QWORD PTR [rsp+0x8],rax
  466b14:	mov    rbp,QWORD PTR [rdi+0x20]
  466b18:	sub    r8,r15
  466b1b:	xor    edi,edi
  466b1d:	mov    QWORD PTR [rsp+0x10],r8
  466b22:	mov    QWORD PTR [rsp+0x40],rdx
  466b27:	mov    QWORD PTR [rsp+0x38],rsi
  466b2c:	mov    QWORD PTR [rsp+0x30],r11
  466b31:	mov    QWORD PTR [rsp+0x28],r15
  466b36:	mov    QWORD PTR [rsp+0x20],r13
  466b3b:	mov    QWORD PTR [rsp+0x18],rbp
  466b40:	jmp    466b7b <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x9b>
  466b42:	mov    rbp,QWORD PTR [rsp+0x18]
  466b47:	add    rbx,rbp
  466b4a:	mov    ebx,DWORD PTR [rbx+0xc]
  466b4d:	mov    rdx,QWORD PTR [rsp+0x40]
  466b52:	mov    rsi,QWORD PTR [rsp+0x38]
  466b57:	mov    r11,QWORD PTR [rsp+0x30]
  466b5c:	mov    r15,QWORD PTR [rsp+0x28]
  466b61:	mov    r13,QWORD PTR [rsp+0x20]
  466b66:	cs nop WORD PTR [rax+rax*1+0x0]
  466b70:	mov    edi,ebx
  466b72:	cmp    r12,r15
  466b75:	je     466cd7 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x1f7>
  466b7b:	movzx  eax,BYTE PTR [r12]
  466b80:	test   al,al
  466b82:	js     466ba0 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0xc0>
  466b84:	inc    r12
  466b87:	mov    eax,eax
  466b89:	xor    ebx,ebx
  466b8b:	cmp    rdx,rax
  466b8e:	jbe    466b70 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x90>
  466b90:	jmp    466c30 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x150>
  466b95:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  466ba0:	mov    ecx,eax
  466ba2:	and    ecx,0x1f
  466ba5:	movzx  r10d,BYTE PTR [r12+0x1]
  466bab:	and    r10d,0x3f
  466baf:	cmp    al,0xdf
  466bb1:	jbe    466bef <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x10f>
  466bb3:	movzx  r9d,BYTE PTR [r12+0x2]
  466bb9:	shl    r10d,0x6
  466bbd:	and    r9d,0x3f
  466bc1:	or     r9d,r10d
  466bc4:	cmp    al,0xf0
  466bc6:	jb     466c0a <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x12a>
  466bc8:	movzx  eax,BYTE PTR [r12+0x3]
  466bce:	add    r12,0x4
  466bd2:	and    ecx,0x7
  466bd5:	shl    ecx,0x12
  466bd8:	shl    r9d,0x6
  466bdc:	and    eax,0x3f
  466bdf:	or     eax,r9d
  466be2:	or     eax,ecx
  466be4:	mov    eax,eax
  466be6:	xor    ebx,ebx
  466be8:	cmp    rdx,rax
  466beb:	jbe    466b70 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x90>
  466bed:	jmp    466c30 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x150>
  466bef:	add    r12,0x2
  466bf3:	shl    ecx,0x6
  466bf6:	or     ecx,r10d
  466bf9:	mov    eax,ecx
  466bfb:	mov    eax,eax
  466bfd:	xor    ebx,ebx
  466bff:	cmp    rdx,rax
  466c02:	jbe    466b70 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x90>
  466c08:	jmp    466c30 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x150>
  466c0a:	add    r12,0x3
  466c0e:	shl    ecx,0xc
  466c11:	or     r9d,ecx
  466c14:	mov    eax,r9d
  466c17:	mov    eax,eax
  466c19:	xor    ebx,ebx
  466c1b:	cmp    rdx,rax
  466c1e:	jbe    466b70 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x90>
  466c24:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  466c30:	movzx  eax,WORD PTR [rsi+rax*2]
  466c34:	test   eax,eax
  466c36:	je     466b70 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x90>
  466c3c:	add    edi,eax
  466c3e:	cmp    r11,rdi
  466c41:	jbe    466cf8 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x218>
  466c47:	mov    ebx,DWORD PTR [r13+rdi*4+0x0]
  466c4c:	test   ebx,ebx
  466c4e:	jns    466b70 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x90>
  466c54:	not    ebx
  466c56:	cmp    QWORD PTR [rsp+0x8],rbx
  466c5b:	jbe    466d08 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x228>
  466c61:	shl    rbx,0x4
  466c65:	mov    eax,DWORD PTR [rbp+rbx*1+0x8]
  466c69:	cmp    eax,0xffffffff
  466c6c:	je     466b42 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x62>
  466c72:	mov    rcx,QWORD PTR [rsp+0x10]
  466c77:	lea    r13,[rcx+r12*1]
  466c7b:	nop    DWORD PTR [rax+rax*1+0x0]
  466c80:	mov    r15d,eax
  466c83:	mov    rsi,QWORD PTR [r14+0x58]
  466c87:	cmp    rsi,r15
  466c8a:	jbe    466ce8 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x208>
  466c8c:	mov    rbp,QWORD PTR [r14+0x50]
  466c90:	mov    eax,DWORD PTR [rbp+r15*8+0x0]
  466c95:	mov    rdx,r13
  466c98:	sub    rdx,rax
  466c9b:	mov    rax,QWORD PTR [rsp+0x80]
  466ca3:	mov    rdi,QWORD PTR [rax]
  466ca6:	mov    rax,QWORD PTR [rax+0x8]
  466caa:	mov    rcx,QWORD PTR [rax]
  466cad:	add    rdx,rcx
  466cb0:	add    rcx,r13
  466cb3:	mov    rsi,r15
  466cb6:	call   595d40 <_RNCINvMs0_NtNtCsbEHIfzOmSq4_10matcher_rs5query8positionNtNtBc_8compiler8Compiled11scan_foldedKb1_Kb0_Es_0Bc_>
  466cbb:	test   al,0x1
  466cbd:	jne    466cd0 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x1f0>
  466cbf:	mov    eax,DWORD PTR [rbp+r15*8+0x4]
  466cc4:	cmp    eax,0xffffffff
  466cc7:	jne    466c80 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x1a0>
  466cc9:	jmp    466b42 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x62>
  466cce:	jmp    466cd9 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x1f9>
  466cd0:	mov    eax,0x1
  466cd5:	jmp    466cd9 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x1f9>
  466cd7:	xor    eax,eax
  466cd9:	add    rsp,0x48
  466cdd:	pop    rbx
  466cde:	pop    r12
  466ce0:	pop    r13
  466ce2:	pop    r14
  466ce4:	pop    r15
  466ce6:	pop    rbp
  466ce7:	ret
  466ce8:	lea    rdx,[rip+0x232901]        # 6995f0 <anon.324334390824c4688d2c2d5af3b67476.165.llvm.3052383187079947138+0x1fa8>
  466cef:	mov    rdi,r15
  466cf2:	call   QWORD PTR [rip+0x239928]        # 6a0620 <_DYNAMIC+0x248>
  466cf8:	lea    rdx,[rip+0x22f919]        # 696618 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.2.llvm.17119286491494515003+0x78>
  466cff:	mov    rsi,r11
  466d02:	call   QWORD PTR [rip+0x239918]        # 6a0620 <_DYNAMIC+0x248>
  466d08:	lea    rdx,[rip+0x22f921]        # 696630 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.2.llvm.17119286491494515003+0x90>
  466d0f:	mov    rdi,rbx
  466d12:	mov    rsi,QWORD PTR [rsp+0x8]
  466d17:	call   QWORD PTR [rip+0x239903]        # 6a0620 <_DYNAMIC+0x248>
