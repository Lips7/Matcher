
/workspace/scratch/batchlab/profile-on-gap12:     file format elf64-x86-64


Disassembly of section .text:

000000000054f8c0 :
  54f8c0:	push   rbp
  54f8c1:	push   r15
  54f8c3:	push   r14
  54f8c5:	push   r13
  54f8c7:	push   r12
  54f8c9:	push   rbx
  54f8ca:	sub    rsp,0x58
  54f8ce:	mov    QWORD PTR [rsp+0x48],r8
  54f8d3:	mov    r8,rdx
  54f8d6:	mov    r14,rsi
  54f8d9:	xor    eax,eax
  54f8db:	sub    rdx,rcx
  54f8de:	cmovae rax,rdx
  54f8e2:	movabs rcx,0xaaaaaaaaaaaaaaab
  54f8ec:	mul    rcx
  54f8ef:	shr    rdx,0x2
  54f8f3:	lea    r9,[rdx+rdx*4]
  54f8f7:	mov    rsi,r8
  54f8fa:	sub    rsi,r9
  54f8fd:	cmp    rsi,r8
  54f900:	ja     54faf1 
  54f906:	mov    r10,rdi
  54f909:	lea    rdi,[rdx+rdx*1]
  54f90d:	cmp    rdi,r8
  54f910:	ja     54fb1c 
  54f916:	lea    r11,[rdx+rdx*2]
  54f91a:	cmp    r11,r8
  54f91d:	ja     54fb03 
  54f923:	lea    rdi,[rdx*4+0x0]
  54f92b:	cmp    rdi,r8
  54f92e:	ja     54fb1c 
  54f934:	mov    rbx,r9
  54f937:	sub    rbx,r8
  54f93a:	ja     54fb19 
  54f940:	xor    edi,edi
  54f942:	test   rsi,rsi
  54f945:	je     54fae0 
  54f94b:	mov    esi,DWORD PTR [r10+0x218]
  54f952:	mov    r15,QWORD PTR [r10+0x208]
  54f959:	xor    r8d,r8d
  54f95c:	xor    r12d,r12d
  54f95f:	xor    r13d,r13d
  54f962:	mov    DWORD PTR [rsp+0x8],0x0
  54f96a:	mov    DWORD PTR [rsp+0x4],0x0
  54f972:	xor    ebp,ebp
  54f974:	mov    QWORD PTR [rsp+0x40],rdx
  54f979:	mov    QWORD PTR [rsp+0x38],rbx
  54f97e:	mov    DWORD PTR [rsp+0xc],esi
  54f982:	mov    QWORD PTR [rsp+0x30],r15
  54f987:	jmp    54fa05 
  54f989:	nop    DWORD PTR [rax+0x0]
  54f990:	mov    QWORD PTR [rsp+0x50],rdi
  54f995:	mov    rdi,QWORD PTR [rsp+0x48]
  54f99a:	lea    rsi,[rsp+0x18]
  54f99f:	mov    rdx,rbp
  54f9a2:	mov    r15,r9
  54f9a5:	mov    rbx,r10
  54f9a8:	mov    DWORD PTR [rsp+0x10],r13d
  54f9ad:	mov    r13,r11
  54f9b0:	mov    DWORD PTR [rsp+0x14],r12d
  54f9b5:	mov    r12d,r8d
  54f9b8:	call   5ad340 
  54f9bd:	mov    r8d,r12d
  54f9c0:	mov    r12d,DWORD PTR [rsp+0x14]
  54f9c5:	mov    esi,DWORD PTR [rsp+0xc]
  54f9c9:	mov    rdi,QWORD PTR [rsp+0x50]
  54f9ce:	mov    r11,r13
  54f9d1:	mov    r13d,DWORD PTR [rsp+0x10]
  54f9d6:	mov    r10,rbx
  54f9d9:	mov    rbx,QWORD PTR [rsp+0x38]
  54f9de:	mov    r9,r15
  54f9e1:	mov    r15,QWORD PTR [rsp+0x30]
  54f9e6:	mov    rdx,QWORD PTR [rsp+0x40]
  54f9eb:	test   al,al
  54f9ed:	jne    54fadd 
  54f9f3:	inc    rbp
  54f9f6:	inc    r14
  54f9f9:	mov    rax,rbx
  54f9fc:	add    rax,rbp
  54f9ff:	je     54fad9 
  54fa05:	movzx  eax,BYTE PTR [r14]
  54fa09:	movzx  eax,WORD PTR [r10+rax*2]
  54fa0e:	mov    ecx,edi
  54fa10:	add    rax,r15
  54fa13:	mov    edi,DWORD PTR [rax+rcx*4]
  54fa16:	mov    DWORD PTR [rsp+0x18],edi
  54fa1a:	movzx  eax,BYTE PTR [r14+rdx*1]
  54fa1f:	movzx  eax,WORD PTR [r10+rax*2]
  54fa24:	mov    ecx,r8d
  54fa27:	add    rax,r15
  54fa2a:	mov    r8d,DWORD PTR [rax+rcx*4]
  54fa2e:	mov    DWORD PTR [rsp+0x1c],r8d
  54fa33:	movzx  eax,BYTE PTR [r14+rdx*2]
  54fa38:	movzx  eax,WORD PTR [r10+rax*2]
  54fa3d:	mov    ecx,r12d
  54fa40:	add    rax,r15
  54fa43:	mov    r12d,DWORD PTR [rax+rcx*4]
  54fa47:	mov    DWORD PTR [rsp+0x20],r12d
  54fa4c:	movzx  eax,BYTE PTR [r14+r11*1]
  54fa51:	movzx  eax,WORD PTR [r10+rax*2]
  54fa56:	mov    ecx,r13d
  54fa59:	add    rax,r15
  54fa5c:	mov    r13d,DWORD PTR [rax+rcx*4]
  54fa60:	mov    DWORD PTR [rsp+0x24],r13d
  54fa65:	movzx  eax,BYTE PTR [r14+rdx*4]
  54fa6a:	movzx  eax,WORD PTR [r10+rax*2]
  54fa6f:	mov    ecx,DWORD PTR [rsp+0x8]
  54fa73:	add    rax,r15
  54fa76:	mov    eax,DWORD PTR [rax+rcx*4]
  54fa79:	mov    DWORD PTR [rsp+0x8],eax
  54fa7d:	mov    DWORD PTR [rsp+0x28],eax
  54fa81:	movzx  eax,BYTE PTR [r14+r9*1]
  54fa86:	movzx  eax,WORD PTR [r10+rax*2]
  54fa8b:	add    rax,r15
  54fa8e:	mov    ecx,DWORD PTR [rsp+0x4]
  54fa92:	mov    eax,DWORD PTR [rax+rcx*4]
  54fa95:	mov    DWORD PTR [rsp+0x4],eax
  54fa99:	mov    DWORD PTR [rsp+0x2c],eax
  54fa9d:	cmp    edi,esi
  54fa9f:	jae    54f990 
  54faa5:	cmp    r8d,esi
  54faa8:	jae    54f990 
  54faae:	cmp    r12d,esi
  54fab1:	jae    54f990 
  54fab7:	cmp    r13d,esi
  54faba:	jae    54f990 
  54fac0:	cmp    DWORD PTR [rsp+0x8],esi
  54fac4:	jae    54f990 
  54faca:	cmp    DWORD PTR [rsp+0x4],esi
  54face:	jb     54f9f3 
  54fad4:	jmp    54f990 
  54fad9:	xor    edi,edi
  54fadb:	jmp    54fae0 
  54fadd:	mov    dil,0x1
  54fae0:	mov    eax,edi
  54fae2:	add    rsp,0x58
  54fae6:	pop    rbx
  54fae7:	pop    r12
  54fae9:	pop    r13
  54faeb:	pop    r14
  54faed:	pop    r15
  54faef:	pop    rbp
  54faf0:	ret
  54faf1:	lea    rcx,[rip+0x149530]        # 699028 
  54faf8:	xor    edi,edi
  54fafa:	mov    rdx,r8
  54fafd:	call   QWORD PTR [rip+0x150305]        # 69fe08 
  54fb03:	mov    rdi,r11
  54fb06:	lea    rcx,[rip+0x149533]        # 699040 
  54fb0d:	mov    rsi,r8
  54fb10:	mov    rdx,r8
  54fb13:	call   QWORD PTR [rip+0x1502ef]        # 69fe08 
  54fb19:	mov    rdi,r9
  54fb1c:	lea    rcx,[rip+0x14951d]        # 699040 
  54fb23:	mov    rsi,r8
  54fb26:	mov    rdx,r8
  54fb29:	call   QWORD PTR [rip+0x1502d9]        # 69fe08 
