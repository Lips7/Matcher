
/workspace/scratch/batchlab/profile-on-views11:     file format elf64-x86-64


Disassembly of section .text:

0000000000551890 :
  551890:	push   rbp
  551891:	push   r15
  551893:	push   r14
  551895:	push   r13
  551897:	push   r12
  551899:	push   rbx
  55189a:	sub    rsp,0x18
  55189e:	mov    r10,rdx
  5518a1:	xor    eax,eax
  5518a3:	sub    rdx,rcx
  5518a6:	cmovae rax,rdx
  5518aa:	movabs rcx,0xaaaaaaaaaaaaaaab
  5518b4:	mul    rcx
  5518b7:	shr    rdx,0x2
  5518bb:	lea    rcx,[rdx+rdx*4]
  5518bf:	mov    r9,r10
  5518c2:	sub    r9,rcx
  5518c5:	cmp    r9,r10
  5518c8:	ja     551a69 
  5518ce:	lea    rax,[rdx+rdx*1]
  5518d2:	cmp    rax,r10
  5518d5:	ja     551a88 
  5518db:	lea    r11,[rdx+rdx*2]
  5518df:	mov    QWORD PTR [rsp+0x10],r11
  5518e4:	cmp    r11,r10
  5518e7:	ja     551a7e 
  5518ed:	lea    rax,[rdx*4+0x0]
  5518f5:	cmp    rax,r10
  5518f8:	ja     551a88 
  5518fe:	cmp    rcx,r10
  551901:	ja     551a85 
  551907:	xor    eax,eax
  551909:	test   r9,r9
  55190c:	je     5519e7 
  551912:	mov    QWORD PTR [rsp+0x8],r8
  551917:	mov    r13d,DWORD PTR [rdi+0x218]
  55191e:	mov    rbx,QWORD PTR [rdi+0x208]
  551925:	xor    r11d,r11d
  551928:	xor    r12d,r12d
  55192b:	xor    r15d,r15d
  55192e:	xor    r14d,r14d
  551931:	xor    ebp,ebp
  551933:	xor    r9d,r9d
  551936:	cs nop WORD PTR [rax+rax*1+0x0]
  551940:	movzx  r8d,BYTE PTR [rsi]
  551944:	movzx  r8d,WORD PTR [rdi+r8*2]
  551949:	mov    r11d,r11d
  55194c:	add    r8,rbx
  55194f:	mov    r11d,DWORD PTR [r8+r11*4]
  551953:	movzx  r8d,BYTE PTR [rsi+rdx*1]
  551958:	movzx  r8d,WORD PTR [rdi+r8*2]
  55195d:	mov    r12d,r12d
  551960:	add    r8,rbx
  551963:	mov    r12d,DWORD PTR [r8+r12*4]
  551967:	movzx  r8d,BYTE PTR [rsi+rdx*2]
  55196c:	movzx  r8d,WORD PTR [rdi+r8*2]
  551971:	mov    r15d,r15d
  551974:	add    r8,rbx
  551977:	mov    r15d,DWORD PTR [r8+r15*4]
  55197b:	lea    r8,[rdx+rdx*2]
  55197f:	movzx  r8d,BYTE PTR [rsi+r8*1]
  551984:	movzx  r8d,WORD PTR [rdi+r8*2]
  551989:	mov    r14d,r14d
  55198c:	add    r8,rbx
  55198f:	mov    r14d,DWORD PTR [r8+r14*4]
  551993:	movzx  r8d,BYTE PTR [rsi+rdx*4]
  551998:	movzx  r8d,WORD PTR [rdi+r8*2]
  55199d:	mov    ebp,ebp
  55199f:	add    r8,rbx
  5519a2:	mov    ebp,DWORD PTR [r8+rbp*4]
  5519a6:	movzx  r8d,BYTE PTR [rsi+rcx*1]
  5519ab:	movzx  r8d,WORD PTR [rdi+r8*2]
  5519b0:	add    r8,rbx
  5519b3:	mov    r9d,r9d
  5519b6:	mov    r9d,DWORD PTR [r8+r9*4]
  5519ba:	cmp    r11d,r13d
  5519bd:	jae    5519e9 
  5519bf:	cmp    r12d,r13d
  5519c2:	jae    5519e9 
  5519c4:	cmp    r15d,r13d
  5519c7:	jae    5519e9 
  5519c9:	cmp    r14d,r13d
  5519cc:	jae    5519e9 
  5519ce:	cmp    ebp,r13d
  5519d1:	jae    5519e9 
  5519d3:	cmp    r9d,r13d
  5519d6:	jae    5519e9 
  5519d8:	inc    rsi
  5519db:	dec    r10
  5519de:	cmp    rcx,r10
  5519e1:	jne    551940 
  5519e7:	jmp    551a5a 
  5519e9:	mov    rdx,QWORD PTR [rsp+0x8]
  5519ee:	mov    eax,DWORD PTR [rdx+0x218]
  5519f4:	cmp    r11d,eax
  5519f7:	jae    551a24 
  5519f9:	mov    r11d,r12d
  5519fc:	cmp    r12d,eax
  5519ff:	jae    551a24 
  551a01:	mov    r11d,r15d
  551a04:	cmp    r15d,eax
  551a07:	jae    551a24 
  551a09:	mov    r11d,r14d
  551a0c:	cmp    r14d,eax
  551a0f:	jae    551a24 
  551a11:	mov    r11d,ebp
  551a14:	cmp    ebp,eax
  551a16:	jae    551a24 
  551a18:	mov    r11d,r9d
  551a1b:	cmp    r9d,eax
  551a1e:	jb     551aab 
  551a24:	mov    rax,QWORD PTR [rdx+0x210]
  551a2b:	mov    ecx,r11d
  551a2e:	sub    rax,rcx
  551a31:	mov    edi,DWORD PTR [rdx+0x220]
  551a37:	imul   rdi,rax
  551a3b:	shr    rdi,0x20
  551a3f:	mov    rsi,QWORD PTR [rdx+0x248]
  551a46:	cmp    rdi,rsi
  551a49:	jae    551a9e 
  551a4b:	mov    rax,QWORD PTR [rdx+0x240]
  551a52:	mov    edx,DWORD PTR [rax+rdi*8]
  551a55:	mov    eax,0x1
  551a5a:	add    rsp,0x18
  551a5e:	pop    rbx
  551a5f:	pop    r12
  551a61:	pop    r13
  551a63:	pop    r14
  551a65:	pop    r15
  551a67:	pop    rbp
  551a68:	ret
  551a69:	lea    rcx,[rip+0x147f48]        # 6999b8 
  551a70:	xor    edi,edi
  551a72:	mov    rsi,r9
  551a75:	mov    rdx,r10
  551a78:	call   QWORD PTR [rip+0x14ecea]        # 6a0768 
  551a7e:	mov    rax,QWORD PTR [rsp+0x10]
  551a83:	jmp    551a88 
  551a85:	mov    rax,rcx
  551a88:	lea    rcx,[rip+0x147f41]        # 6999d0 
  551a8f:	mov    rdi,rax
  551a92:	mov    rsi,r10
  551a95:	mov    rdx,r10
  551a98:	call   QWORD PTR [rip+0x14ecca]        # 6a0768 
  551a9e:	lea    rdx,[rip+0x147d03]        # 6997a8 
  551aa5:	call   QWORD PTR [rip+0x14ec85]        # 6a0730 
  551aab:	lea    rdi,[rip+0x148aa6]        # 69a558 
  551ab2:	call   QWORD PTR [rip+0x14edf0]        # 6a08a8 
