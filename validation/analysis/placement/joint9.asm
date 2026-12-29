
/workspace/scratch/batchlab/profile-on-joint9:     file format elf64-x86-64


Disassembly of section .text:

0000000000466a80 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_>:
  466a80:	push   rbp
  466a81:	push   r15
  466a83:	push   r14
  466a85:	push   r13
  466a87:	push   r12
  466a89:	push   rbx
  466a8a:	sub    rsp,0x48
  466a8e:	xor    eax,eax
  466a90:	test   r8,r8
  466a93:	je     466c6e <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x1ee>
  466a99:	mov    r14,r9
  466a9c:	mov    r12,rcx
  466a9f:	lea    r15,[rcx+r8*1]
  466aa3:	mov    r13,QWORD PTR [rdi+0x8]
  466aa7:	mov    r11,QWORD PTR [rdi+0x10]
  466aab:	mov    rax,QWORD PTR [rdi+0x28]
  466aaf:	mov    QWORD PTR [rsp+0x8],rax
  466ab4:	mov    rbp,QWORD PTR [rdi+0x20]
  466ab8:	sub    r8,r15
  466abb:	xor    edi,edi
  466abd:	mov    QWORD PTR [rsp+0x10],r8
  466ac2:	mov    QWORD PTR [rsp+0x40],rdx
  466ac7:	mov    QWORD PTR [rsp+0x38],rsi
  466acc:	mov    QWORD PTR [rsp+0x30],r11
  466ad1:	mov    QWORD PTR [rsp+0x28],r15
  466ad6:	mov    QWORD PTR [rsp+0x20],r13
  466adb:	mov    QWORD PTR [rsp+0x18],rbp
  466ae0:	jmp    466b1b <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x9b>
  466ae2:	mov    rbp,QWORD PTR [rsp+0x18]
  466ae7:	add    rbx,rbp
  466aea:	mov    ebx,DWORD PTR [rbx+0xc]
  466aed:	mov    rdx,QWORD PTR [rsp+0x40]
  466af2:	mov    rsi,QWORD PTR [rsp+0x38]
  466af7:	mov    r11,QWORD PTR [rsp+0x30]
  466afc:	mov    r15,QWORD PTR [rsp+0x28]
  466b01:	mov    r13,QWORD PTR [rsp+0x20]
  466b06:	cs nop WORD PTR [rax+rax*1+0x0]
  466b10:	mov    edi,ebx
  466b12:	cmp    r12,r15
  466b15:	je     466c77 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x1f7>
  466b1b:	movzx  eax,BYTE PTR [r12]
  466b20:	test   al,al
  466b22:	js     466b40 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0xc0>
  466b24:	inc    r12
  466b27:	mov    eax,eax
  466b29:	xor    ebx,ebx
  466b2b:	cmp    rdx,rax
  466b2e:	jbe    466b10 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x90>
  466b30:	jmp    466bd0 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x150>
  466b35:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  466b40:	mov    ecx,eax
  466b42:	and    ecx,0x1f
  466b45:	movzx  r10d,BYTE PTR [r12+0x1]
  466b4b:	and    r10d,0x3f
  466b4f:	cmp    al,0xdf
  466b51:	jbe    466b8f <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x10f>
  466b53:	movzx  r9d,BYTE PTR [r12+0x2]
  466b59:	shl    r10d,0x6
  466b5d:	and    r9d,0x3f
  466b61:	or     r9d,r10d
  466b64:	cmp    al,0xf0
  466b66:	jb     466baa <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x12a>
  466b68:	movzx  eax,BYTE PTR [r12+0x3]
  466b6e:	add    r12,0x4
  466b72:	and    ecx,0x7
  466b75:	shl    ecx,0x12
  466b78:	shl    r9d,0x6
  466b7c:	and    eax,0x3f
  466b7f:	or     eax,r9d
  466b82:	or     eax,ecx
  466b84:	mov    eax,eax
  466b86:	xor    ebx,ebx
  466b88:	cmp    rdx,rax
  466b8b:	jbe    466b10 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x90>
  466b8d:	jmp    466bd0 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x150>
  466b8f:	add    r12,0x2
  466b93:	shl    ecx,0x6
  466b96:	or     ecx,r10d
  466b99:	mov    eax,ecx
  466b9b:	mov    eax,eax
  466b9d:	xor    ebx,ebx
  466b9f:	cmp    rdx,rax
  466ba2:	jbe    466b10 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x90>
  466ba8:	jmp    466bd0 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x150>
  466baa:	add    r12,0x3
  466bae:	shl    ecx,0xc
  466bb1:	or     r9d,ecx
  466bb4:	mov    eax,r9d
  466bb7:	mov    eax,eax
  466bb9:	xor    ebx,ebx
  466bbb:	cmp    rdx,rax
  466bbe:	jbe    466b10 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x90>
  466bc4:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  466bd0:	movzx  eax,WORD PTR [rsi+rax*2]
  466bd4:	test   eax,eax
  466bd6:	je     466b10 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x90>
  466bdc:	add    edi,eax
  466bde:	cmp    r11,rdi
  466be1:	jbe    466c98 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x218>
  466be7:	mov    ebx,DWORD PTR [r13+rdi*4+0x0]
  466bec:	test   ebx,ebx
  466bee:	jns    466b10 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x90>
  466bf4:	not    ebx
  466bf6:	cmp    QWORD PTR [rsp+0x8],rbx
  466bfb:	jbe    466ca8 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x228>
  466c01:	shl    rbx,0x4
  466c05:	mov    eax,DWORD PTR [rbp+rbx*1+0x8]
  466c09:	cmp    eax,0xffffffff
  466c0c:	je     466ae2 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x62>
  466c12:	mov    rcx,QWORD PTR [rsp+0x10]
  466c17:	lea    r13,[rcx+r12*1]
  466c1b:	nop    DWORD PTR [rax+rax*1+0x0]
  466c20:	mov    r15d,eax
  466c23:	mov    rsi,QWORD PTR [r14+0x58]
  466c27:	cmp    rsi,r15
  466c2a:	jbe    466c88 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x208>
  466c2c:	mov    rbp,QWORD PTR [r14+0x50]
  466c30:	mov    eax,DWORD PTR [rbp+r15*8+0x0]
  466c35:	mov    rdx,r13
  466c38:	sub    rdx,rax
  466c3b:	mov    rax,QWORD PTR [rsp+0x80]
  466c43:	mov    rdi,QWORD PTR [rax]
  466c46:	mov    rax,QWORD PTR [rax+0x8]
  466c4a:	mov    rcx,QWORD PTR [rax]
  466c4d:	add    rdx,rcx
  466c50:	add    rcx,r13
  466c53:	mov    rsi,r15
  466c56:	call   595440 <_RNCINvMs0_NtNtCsbEHIfzOmSq4_10matcher_rs5query8positionNtNtBc_8compiler8Compiled11scan_foldedKb1_Kb0_Es_0Bc_>
  466c5b:	test   al,0x1
  466c5d:	jne    466c70 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x1f0>
  466c5f:	mov    eax,DWORD PTR [rbp+r15*8+0x4]
  466c64:	cmp    eax,0xffffffff
  466c67:	jne    466c20 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x1a0>
  466c69:	jmp    466ae2 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x62>
  466c6e:	jmp    466c79 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x1f9>
  466c70:	mov    eax,0x1
  466c75:	jmp    466c79 <_RINvMNtNtCsbEHIfzOmSq4_10matcher_rs6search3xorNtB3_4Rows4walkKb0_jNCINvMs0_B3_INtB3_4TrieKb1_E11walk_labelsKBY_jNCINvB17_11occurrencesjNCINvMs_NtB5_12double_arrayINtB5_11DoubleArrayB1e_NtB2h_9CharStartE11occurrencesjNCINvMs0_NtNtB7_5query8positionNtNtB7_8compiler8Compiled11scan_foldedKB1q_KBY_Es_0E0E0E0EB7_+0x1f9>
  466c77:	xor    eax,eax
  466c79:	add    rsp,0x48
  466c7d:	pop    rbx
  466c7e:	pop    r12
  466c80:	pop    r13
  466c82:	pop    r14
  466c84:	pop    r15
  466c86:	pop    rbp
  466c87:	ret
  466c88:	lea    rdx,[rip+0x230da1]        # 697a30 <anon.324334390824c4688d2c2d5af3b67476.166.llvm.11818222636899767807+0x1f90>
  466c8f:	mov    rdi,r15
  466c92:	call   QWORD PTR [rip+0x237d80]        # 69ea18 <_DYNAMIC+0x248>
  466c98:	lea    rdx,[rip+0x22ddb9]        # 694a58 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.2.llvm.17119286491494515003+0x78>
  466c9f:	mov    rsi,r11
  466ca2:	call   QWORD PTR [rip+0x237d70]        # 69ea18 <_DYNAMIC+0x248>
  466ca8:	lea    rdx,[rip+0x22ddc1]        # 694a70 <anon.1b1a27e1dd4f3613dae27ec2d3049c96.2.llvm.17119286491494515003+0x90>
  466caf:	mov    rdi,rbx
  466cb2:	mov    rsi,QWORD PTR [rsp+0x8]
  466cb7:	call   QWORD PTR [rip+0x237d5b]        # 69ea18 <_DYNAMIC+0x248>
