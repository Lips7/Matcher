
/workspace/scratch/batchlab/profile-on-gap12:     file format elf64-x86-64


Disassembly of section .text:

000000000054ffe0 :
  54ffe0:	push   rbp
  54ffe1:	push   r15
  54ffe3:	push   r14
  54ffe5:	push   r13
  54ffe7:	push   r12
  54ffe9:	push   rbx
  54ffea:	sub    rsp,0x68
  54ffee:	mov    QWORD PTR [rsp+0x58],r8
  54fff3:	mov    r8,rdx
  54fff6:	mov    r14,rsi
  54fff9:	xor    eax,eax
  54fffb:	sub    rdx,rcx
  54fffe:	cmovae rax,rdx
  550002:	movabs rcx,0xaaaaaaaaaaaaaaab
  55000c:	mul    rcx
  55000f:	mov    r9,rdx
  550012:	shr    r9,0x2
  550016:	lea    rcx,[r9+r9*4]
  55001a:	mov    rsi,r8
  55001d:	mov    QWORD PTR [rsp+0x20],rcx
  550022:	sub    rsi,rcx
  550025:	cmp    rsi,r8
  550028:	ja     5501f7 
  55002e:	mov    r15,rdi
  550031:	lea    rdi,[r9+r9*1]
  550035:	cmp    rdi,r8
  550038:	ja     550224 
  55003e:	lea    r11,[r9+r9*2]
  550042:	cmp    r11,r8
  550045:	ja     550209 
  55004b:	lea    rdi,[r9*4+0x0]
  550053:	cmp    rdi,r8
  550056:	ja     550224 
  55005c:	lea    r12,[r9+r9*4]
  550060:	sub    r12,r8
  550063:	ja     55021f 
  550069:	xor    edi,edi
  55006b:	test   rsi,rsi
  55006e:	je     5501e6 
  550074:	mov    esi,DWORD PTR [r15+0x218]
  55007b:	mov    rbx,QWORD PTR [r15+0x208]
  550082:	xor    r8d,r8d
  550085:	xor    r13d,r13d
  550088:	xor    edx,edx
  55008a:	mov    DWORD PTR [rsp+0x10],0x0
  550092:	mov    DWORD PTR [rsp+0xc],0x0
  55009a:	xor    ebp,ebp
  55009c:	mov    QWORD PTR [rsp+0x50],r15
  5500a1:	mov    QWORD PTR [rsp+0x48],r12
  5500a6:	mov    DWORD PTR [rsp+0x14],esi
  5500aa:	mov    QWORD PTR [rsp+0x40],r11
  5500af:	jmp    5500d6 
  5500b1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  5500c0:	inc    rbp
  5500c3:	inc    r14
  5500c6:	mov    rax,r12
  5500c9:	add    rax,rbp
  5500cc:	mov    edx,DWORD PTR [rsp+0x1c]
  5500d0:	je     5501e4 
  5500d6:	movzx  eax,BYTE PTR [r14]
  5500da:	movzx  eax,WORD PTR [r15+rax*2]
  5500df:	mov    ecx,r8d
  5500e2:	add    rax,rbx
  5500e5:	mov    r8d,DWORD PTR [rax+rcx*4]
  5500e9:	mov    DWORD PTR [rsp+0x28],r8d
  5500ee:	movzx  eax,BYTE PTR [r14+r9*1]
  5500f3:	movzx  eax,WORD PTR [r15+rax*2]
  5500f8:	mov    ecx,edi
  5500fa:	add    rax,rbx
  5500fd:	mov    edi,DWORD PTR [rax+rcx*4]
  550100:	mov    DWORD PTR [rsp+0x2c],edi
  550104:	movzx  eax,BYTE PTR [r14+r9*2]
  550109:	movzx  eax,WORD PTR [r15+rax*2]
  55010e:	mov    ecx,r13d
  550111:	add    rax,rbx
  550114:	mov    r13d,DWORD PTR [rax+rcx*4]
  550118:	mov    DWORD PTR [rsp+0x30],r13d
  55011d:	movzx  eax,BYTE PTR [r14+r11*1]
  550122:	movzx  eax,WORD PTR [r15+rax*2]
  550127:	mov    ecx,edx
  550129:	add    rax,rbx
  55012c:	mov    edx,DWORD PTR [rax+rcx*4]
  55012f:	mov    DWORD PTR [rsp+0x34],edx
  550133:	movzx  eax,BYTE PTR [r14+r9*4]
  550138:	movzx  eax,WORD PTR [r15+rax*2]
  55013d:	mov    ecx,DWORD PTR [rsp+0x10]
  550141:	add    rax,rbx
  550144:	mov    r10d,DWORD PTR [rax+rcx*4]
  550148:	mov    DWORD PTR [rsp+0x38],r10d
  55014d:	mov    eax,edi
  55014f:	or     eax,r8d
  550152:	mov    ecx,r13d
  550155:	mov    DWORD PTR [rsp+0x1c],edx
  550159:	or     ecx,edx
  55015b:	or     ecx,eax
  55015d:	mov    rax,QWORD PTR [rsp+0x20]
  550162:	movzx  eax,BYTE PTR [r14+rax*1]
  550167:	movzx  eax,WORD PTR [r15+rax*2]
  55016c:	mov    edx,DWORD PTR [rsp+0xc]
  550170:	add    rax,rbx
  550173:	mov    edx,DWORD PTR [rax+rdx*4]
  550176:	mov    DWORD PTR [rsp+0x3c],edx
  55017a:	mov    DWORD PTR [rsp+0x10],r10d
  55017f:	mov    DWORD PTR [rsp+0xc],edx
  550183:	or     r10d,edx
  550186:	or     r10d,ecx
  550189:	cmp    r10d,esi
  55018c:	jb     5500c0 
  550192:	mov    QWORD PTR [rsp+0x60],rdi
  550197:	mov    rdi,QWORD PTR [rsp+0x58]
  55019c:	lea    rsi,[rsp+0x28]
  5501a1:	mov    rdx,rbp
  5501a4:	mov    DWORD PTR [rsp+0x18],r13d
  5501a9:	mov    r13,r9
  5501ac:	mov    r15d,r8d
  5501af:	call   5ad340 
  5501b4:	mov    r8d,r15d
  5501b7:	mov    esi,DWORD PTR [rsp+0x14]
  5501bb:	mov    rdi,QWORD PTR [rsp+0x60]
  5501c0:	mov    r11,QWORD PTR [rsp+0x40]
  5501c5:	mov    r15,QWORD PTR [rsp+0x50]
  5501ca:	mov    r12,QWORD PTR [rsp+0x48]
  5501cf:	mov    r9,r13
  5501d2:	mov    r13d,DWORD PTR [rsp+0x18]
  5501d7:	test   al,al
  5501d9:	je     5500c0 
  5501df:	mov    dil,0x1
  5501e2:	jmp    5501e6 
  5501e4:	xor    edi,edi
  5501e6:	mov    eax,edi
  5501e8:	add    rsp,0x68
  5501ec:	pop    rbx
  5501ed:	pop    r12
  5501ef:	pop    r13
  5501f1:	pop    r14
  5501f3:	pop    r15
  5501f5:	pop    rbp
  5501f6:	ret
  5501f7:	lea    rcx,[rip+0x148e2a]        # 699028 
  5501fe:	xor    edi,edi
  550200:	mov    rdx,r8
  550203:	call   QWORD PTR [rip+0x14fbff]        # 69fe08 
  550209:	mov    rdi,r11
  55020c:	lea    rcx,[rip+0x148e2d]        # 699040 
  550213:	mov    rsi,r8
  550216:	mov    rdx,r8
  550219:	call   QWORD PTR [rip+0x14fbe9]        # 69fe08 
  55021f:	mov    rdi,QWORD PTR [rsp+0x20]
  550224:	lea    rcx,[rip+0x148e15]        # 699040 
  55022b:	mov    rsi,r8
  55022e:	mov    rdx,r8
  550231:	call   QWORD PTR [rip+0x14fbd1]        # 69fe08 
