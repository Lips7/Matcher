
/workspace/scratch/batchlab/profile-on-columns12:     file format elf64-x86-64


Disassembly of section .text:

0000000000543f20 :
  543f20:	push   rbp
  543f21:	push   r15
  543f23:	push   r14
  543f25:	push   r13
  543f27:	push   r12
  543f29:	push   rbx
  543f2a:	sub    rsp,0x68
  543f2e:	mov    r9,rdx
  543f31:	mov    QWORD PTR [rsp+0x58],rsi
  543f36:	xor    eax,eax
  543f38:	sub    rdx,rcx
  543f3b:	cmovae rax,rdx
  543f3f:	movabs rcx,0xaaaaaaaaaaaaaaab
  543f49:	mul    rcx
  543f4c:	mov    r12,rdx
  543f4f:	shr    r12,0x2
  543f53:	lea    rcx,[r12+r12*4]
  543f57:	mov    rax,r9
  543f5a:	mov    QWORD PTR [rsp+0x40],rcx
  543f5f:	sub    rax,rcx
  543f62:	mov    QWORD PTR [rsp+0x48],rax
  543f67:	cmp    rax,r9
  543f6a:	ja     5444ac 
  543f70:	lea    rax,[r12+r12*1]
  543f74:	mov    rdx,rax
  543f77:	cmp    rax,r9
  543f7a:	ja     5444c3 
  543f80:	lea    rax,[r12+r12*2]
  543f84:	mov    QWORD PTR [rsp+0x38],rax
  543f89:	cmp    rax,r9
  543f8c:	ja     5444d9 
  543f92:	lea    rax,[r12*4+0x0]
  543f9a:	mov    QWORD PTR [rsp+0x30],rax
  543f9f:	cmp    rax,r9
  543fa2:	ja     5444f1 
  543fa8:	lea    rax,[r12+r12*4]
  543fac:	cmp    rax,r9
  543faf:	ja     544509 
  543fb5:	xor    eax,eax
  543fb7:	cmp    QWORD PTR [rsp+0x48],0x0
  543fbd:	je     54449d 
  543fc3:	mov    rcx,QWORD PTR [rsp+0x58]
  543fc8:	add    QWORD PTR [rsp+0x30],rcx
  543fcd:	add    QWORD PTR [rsp+0x38],rcx
  543fd2:	mov    r9,rdx
  543fd5:	add    r9,rcx
  543fd8:	add    r12,rcx
  543fdb:	add    QWORD PTR [rsp+0x40],rcx
  543fe0:	mov    ebp,DWORD PTR [rdi+0x218]
  543fe6:	mov    rcx,QWORD PTR [r8]
  543fe9:	mov    QWORD PTR [rsp+0x8],rcx
  543fee:	mov    rcx,QWORD PTR [r8+0x8]
  543ff2:	mov    QWORD PTR [rsp+0x28],rcx
  543ff7:	mov    rcx,QWORD PTR [r8+0x10]
  543ffb:	mov    QWORD PTR [rsp+0x20],rcx
  544000:	mov    rcx,QWORD PTR [r8+0x18]
  544004:	mov    QWORD PTR [rsp+0x18],rcx
  544009:	mov    rcx,QWORD PTR [r8+0x20]
  54400d:	mov    QWORD PTR [rsp+0x10],rcx
  544012:	mov    rcx,QWORD PTR [r8+0x28]
  544016:	mov    QWORD PTR [rsp],rcx
  54401a:	mov    r15,QWORD PTR [rdi+0x208]
  544021:	xor    r10d,r10d
  544024:	xor    ebx,ebx
  544026:	xor    r14d,r14d
  544029:	xor    r11d,r11d
  54402c:	xor    ecx,ecx
  54402e:	xor    esi,esi
  544030:	mov    QWORD PTR [rsp+0x50],r9
  544035:	mov    QWORD PTR [rsp+0x60],r12
  54403a:	jmp    544053 
  54403c:	nop    DWORD PTR [rax+0x0]
  544040:	inc    rsi
  544043:	cmp    QWORD PTR [rsp+0x48],rsi
  544048:	mov    r12,QWORD PTR [rsp+0x60]
  54404d:	je     544497 
  544053:	mov    rdx,QWORD PTR [rsp+0x58]
  544058:	movzx  edx,BYTE PTR [rdx+rsi*1]
  54405c:	movzx  edx,WORD PTR [rdi+rdx*2]
  544060:	mov    eax,eax
  544062:	add    rdx,r15
  544065:	mov    eax,DWORD PTR [rdx+rax*4]
  544068:	movzx  edx,BYTE PTR [r12+rsi*1]
  54406d:	movzx  edx,WORD PTR [rdi+rdx*2]
  544071:	mov    r8d,r10d
  544074:	add    rdx,r15
  544077:	mov    r10d,DWORD PTR [rdx+r8*4]
  54407b:	movzx  edx,BYTE PTR [r9+rsi*1]
  544080:	movzx  edx,WORD PTR [rdi+rdx*2]
  544084:	mov    r8d,ebx
  544087:	add    rdx,r15
  54408a:	mov    ebx,DWORD PTR [rdx+r8*4]
  54408e:	mov    rdx,QWORD PTR [rsp+0x38]
  544093:	movzx  edx,BYTE PTR [rdx+rsi*1]
  544097:	movzx  edx,WORD PTR [rdi+rdx*2]
  54409b:	mov    r8d,r14d
  54409e:	add    rdx,r15
  5440a1:	mov    r14d,DWORD PTR [rdx+r8*4]
  5440a5:	mov    rdx,QWORD PTR [rsp+0x30]
  5440aa:	movzx  edx,BYTE PTR [rdx+rsi*1]
  5440ae:	movzx  edx,WORD PTR [rdi+rdx*2]
  5440b2:	mov    r8d,r11d
  5440b5:	add    rdx,r15
  5440b8:	mov    r11d,DWORD PTR [rdx+r8*4]
  5440bc:	mov    rdx,QWORD PTR [rsp+0x40]
  5440c1:	movzx  edx,BYTE PTR [rdx+rsi*1]
  5440c5:	movzx  edx,WORD PTR [rdi+rdx*2]
  5440c9:	add    rdx,r15
  5440cc:	mov    ecx,ecx
  5440ce:	mov    ecx,DWORD PTR [rdx+rcx*4]
  5440d1:	cmp    eax,ebp
  5440d3:	jae    5440f0 
  5440d5:	cmp    r10d,ebp
  5440d8:	jae    5440f0 
  5440da:	cmp    ebx,ebp
  5440dc:	jae    5440f0 
  5440de:	cmp    r14d,ebp
  5440e1:	jae    5440f0 
  5440e3:	cmp    r11d,ebp
  5440e6:	jae    5440f0 
  5440e8:	cmp    ecx,ebp
  5440ea:	jb     544040 
  5440f0:	mov    rdx,QWORD PTR [rsp+0x8]
  5440f5:	mov    r9d,DWORD PTR [rdx+0x218]
  5440fc:	cmp    eax,r9d
  5440ff:	jb     544165 
  544101:	mov    rdx,QWORD PTR [rsp+0x18]
  544106:	mov    r12,QWORD PTR [rdx]
  544109:	lea    r13,[rsi+r12*1]
  54410d:	inc    r13
  544110:	mov    rdx,QWORD PTR [rsp+0x10]
  544115:	mov    r8,QWORD PTR [rdx]
  544118:	cmp    r13,r8
  54411b:	jbe    544165 
  54411d:	mov    rdx,QWORD PTR [rsp]
  544121:	mov    r9,QWORD PTR [rdx+0x3ff0]
  544128:	cmp    r9,0x155
  54412f:	je     54449b 
  544135:	jae    544521 
  54413b:	sub    r12d,r8d
  54413e:	lea    r8d,[rsi+r12*1]
  544142:	inc    r8d
  544145:	mov    rdx,QWORD PTR [rsp]
  544149:	mov    DWORD PTR [rdx+r9*8],eax
  54414d:	mov    DWORD PTR [rdx+r9*8+0x4],r8d
  544152:	inc    QWORD PTR [rdx+0x3ff0]
  544159:	mov    rdx,QWORD PTR [rsp+0x8]
  54415e:	mov    r9d,DWORD PTR [rdx+0x218]
  544165:	cmp    r10d,r9d
  544168:	jb     544200 
  54416e:	mov    rdx,QWORD PTR [rsp+0x28]
  544173:	mov    r8,QWORD PTR [rdx]
  544176:	mov    rdx,QWORD PTR [rsp+0x20]
  54417b:	mov    r12,QWORD PTR [rdx]
  54417e:	sub    r8,r12
  544181:	cmp    rsi,r8
  544184:	jb     544200 
  544186:	mov    rdx,QWORD PTR [rsp+0x18]
  54418b:	add    r12,QWORD PTR [rdx]
  54418e:	lea    r13,[rsi+r12*1]
  544192:	inc    r13
  544195:	mov    rdx,QWORD PTR [rsp+0x10]
  54419a:	mov    r8,QWORD PTR [rdx]
  54419d:	cmp    r13,r8
  5441a0:	jbe    544200 
  5441a2:	mov    rdx,QWORD PTR [rsp]
  5441a6:	mov    r9,QWORD PTR [rdx+0x3ff8]
  5441ad:	cmp    r9,0x155
  5441b4:	je     54449b 
  5441ba:	jae    544521 
  5441c0:	sub    r12,r8
  5441c3:	lea    r8,[rsi+r12*1]
  5441c7:	inc    r8
  5441ca:	mov    rdx,QWORD PTR [rsp]
  5441ce:	mov    DWORD PTR [rdx+r9*8+0xaa8],r10d
  5441d6:	mov    DWORD PTR [rdx+r9*8+0xaac],r8d
  5441de:	inc    QWORD PTR [rdx+0x3ff8]
  5441e5:	mov    rdx,QWORD PTR [rsp+0x8]
  5441ea:	mov    r9d,DWORD PTR [rdx+0x218]
  5441f1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  544200:	cmp    ebx,r9d
  544203:	jb     5442a0 
  544209:	mov    rdx,QWORD PTR [rsp+0x28]
  54420e:	mov    r8,QWORD PTR [rdx]
  544211:	mov    rdx,QWORD PTR [rsp+0x20]
  544216:	mov    r12,QWORD PTR [rdx]
  544219:	sub    r8,r12
  54421c:	cmp    rsi,r8
  54421f:	jb     5442a0 
  544221:	mov    rdx,QWORD PTR [rsp+0x18]
  544226:	mov    r13,QWORD PTR [rdx]
  544229:	lea    r8,[r12*2+0x0]
  544231:	add    r8,r13
  544234:	lea    rdx,[rsi+r8*1]
  544238:	inc    rdx
  54423b:	mov    r8,QWORD PTR [rsp+0x10]
  544240:	mov    r8,QWORD PTR [r8]
  544243:	cmp    rdx,r8
  544246:	jbe    5442a0 
  544248:	mov    rdx,QWORD PTR [rsp]
  54424c:	mov    r9,QWORD PTR [rdx+0x4000]
  544253:	cmp    r9,0x155
  54425a:	je     54449b 
  544260:	jae    544521 
  544266:	lea    edx,[r13+r12*2+0x0]
  54426b:	sub    edx,r8d
  54426e:	add    edx,esi
  544270:	inc    edx
  544272:	mov    r8,QWORD PTR [rsp]
  544276:	mov    DWORD PTR [r8+r9*8+0x1550],ebx
  54427e:	mov    DWORD PTR [r8+r9*8+0x1554],edx
  544286:	inc    QWORD PTR [r8+0x4000]
  54428d:	mov    rdx,QWORD PTR [rsp+0x8]
  544292:	mov    r9d,DWORD PTR [rdx+0x218]
  544299:	nop    DWORD PTR [rax+0x0]
  5442a0:	cmp    r14d,r9d
  5442a3:	jb     544350 
  5442a9:	mov    rdx,QWORD PTR [rsp+0x28]
  5442ae:	mov    rdx,QWORD PTR [rdx]
  5442b1:	mov    r8,QWORD PTR [rsp+0x20]
  5442b6:	mov    r13,QWORD PTR [r8]
  5442b9:	sub    rdx,r13
  5442bc:	cmp    rsi,rdx
  5442bf:	jb     544350 
  5442c5:	mov    rdx,QWORD PTR [rsp+0x18]
  5442ca:	mov    r12,QWORD PTR [rdx]
  5442cd:	lea    rdx,[r13*2+0x0]
  5442d5:	add    rdx,r13
  5442d8:	add    rdx,r12
  5442db:	add    rdx,rsi
  5442de:	inc    rdx
  5442e1:	mov    r8,QWORD PTR [rsp+0x10]
  5442e6:	mov    r8,QWORD PTR [r8]
  5442e9:	cmp    rdx,r8
  5442ec:	jbe    544350 
  5442ee:	mov    rdx,QWORD PTR [rsp]
  5442f2:	mov    r9,QWORD PTR [rdx+0x4008]
  5442f9:	cmp    r9,0x155
  544300:	je     54449b 
  544306:	jae    544521 
  54430c:	lea    edx,[r13+r13*2+0x0]
  544311:	add    r12d,edx
  544314:	sub    r12d,r8d
  544317:	lea    edx,[rsi+r12*1]
  54431b:	inc    edx
  54431d:	mov    r8,QWORD PTR [rsp]
  544321:	mov    DWORD PTR [r8+r9*8+0x1ff8],r14d
  544329:	mov    DWORD PTR [r8+r9*8+0x1ffc],edx
  544331:	inc    QWORD PTR [r8+0x4008]
  544338:	mov    rdx,QWORD PTR [rsp+0x8]
  54433d:	mov    r9d,DWORD PTR [rdx+0x218]
  544344:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  544350:	cmp    r11d,r9d
  544353:	jb     5443f0 
  544359:	mov    rdx,QWORD PTR [rsp+0x28]
  54435e:	mov    rdx,QWORD PTR [rdx]
  544361:	mov    r8,QWORD PTR [rsp+0x20]
  544366:	mov    r12,QWORD PTR [r8]
  544369:	sub    rdx,r12
  54436c:	cmp    rsi,rdx
  54436f:	jb     5443f0 
  544371:	mov    rdx,QWORD PTR [rsp+0x18]
  544376:	mov    r13,QWORD PTR [rdx]
  544379:	lea    rdx,[r12*4+0x0]
  544381:	add    rdx,r13
  544384:	add    rdx,rsi
  544387:	inc    rdx
  54438a:	mov    r8,QWORD PTR [rsp+0x10]
  54438f:	mov    r8,QWORD PTR [r8]
  544392:	cmp    rdx,r8
  544395:	jbe    5443f0 
  544397:	mov    rdx,QWORD PTR [rsp]
  54439b:	mov    r9,QWORD PTR [rdx+0x4010]
  5443a2:	cmp    r9,0x155
  5443a9:	je     54449b 
  5443af:	jae    544521 
  5443b5:	lea    edx,[r13+r12*4+0x0]
  5443ba:	sub    edx,r8d
  5443bd:	add    edx,esi
  5443bf:	inc    edx
  5443c1:	mov    r8,QWORD PTR [rsp]
  5443c5:	mov    DWORD PTR [r8+r9*8+0x2aa0],r11d
  5443cd:	mov    DWORD PTR [r8+r9*8+0x2aa4],edx
  5443d5:	inc    QWORD PTR [r8+0x4010]
  5443dc:	mov    rdx,QWORD PTR [rsp+0x8]
  5443e1:	mov    r9d,DWORD PTR [rdx+0x218]
  5443e8:	nop    DWORD PTR [rax+rax*1+0x0]
  5443f0:	cmp    ecx,r9d
  5443f3:	mov    r9,QWORD PTR [rsp+0x50]
  5443f8:	jb     544040 
  5443fe:	mov    rdx,QWORD PTR [rsp+0x28]
  544403:	mov    rdx,QWORD PTR [rdx]
  544406:	mov    r8,QWORD PTR [rsp+0x20]
  54440b:	mov    r13,QWORD PTR [r8]
  54440e:	sub    rdx,r13
  544411:	cmp    rsi,rdx
  544414:	jb     544040 
  54441a:	mov    rdx,QWORD PTR [rsp+0x18]
  54441f:	mov    r12,QWORD PTR [rdx]
  544422:	lea    rdx,[r13*4+0x0]
  54442a:	add    rdx,r13
  54442d:	add    rdx,r12
  544430:	add    rdx,rsi
  544433:	inc    rdx
  544436:	mov    r8,QWORD PTR [rsp+0x10]
  54443b:	mov    r8,QWORD PTR [r8]
  54443e:	cmp    rdx,r8
  544441:	jbe    544040 
  544447:	mov    rdx,QWORD PTR [rsp]
  54444b:	mov    r9,QWORD PTR [rdx+0x4018]
  544452:	cmp    r9,0x155
  544459:	je     54449b 
  54445b:	jae    544521 
  544461:	lea    edx,[r13+r13*4+0x0]
  544466:	add    r12d,edx
  544469:	sub    r12d,r8d
  54446c:	lea    edx,[rsi+r12*1]
  544470:	inc    edx
  544472:	mov    r8,QWORD PTR [rsp]
  544476:	mov    DWORD PTR [r8+r9*8+0x3548],ecx
  54447e:	mov    DWORD PTR [r8+r9*8+0x354c],edx
  544486:	inc    QWORD PTR [r8+0x4018]
  54448d:	mov    r9,QWORD PTR [rsp+0x50]
  544492:	jmp    544040 
  544497:	xor    eax,eax
  544499:	jmp    54449d 
  54449b:	mov    al,0x1
  54449d:	add    rsp,0x68
  5444a1:	pop    rbx
  5444a2:	pop    r12
  5444a4:	pop    r13
  5444a6:	pop    r14
  5444a8:	pop    r15
  5444aa:	pop    rbp
  5444ab:	ret
  5444ac:	lea    rcx,[rip+0x1455e5]        # 689a98 
  5444b3:	xor    edi,edi
  5444b5:	mov    rsi,QWORD PTR [rsp+0x48]
  5444ba:	mov    rdx,r9
  5444bd:	call   QWORD PTR [rip+0x14c3b5]        # 690878 
  5444c3:	mov    rdi,rdx
  5444c6:	lea    rcx,[rip+0x1455e3]        # 689ab0 
  5444cd:	mov    rsi,r9
  5444d0:	mov    rdx,r9
  5444d3:	call   QWORD PTR [rip+0x14c39f]        # 690878 
  5444d9:	mov    rdi,QWORD PTR [rsp+0x38]
  5444de:	lea    rcx,[rip+0x1455cb]        # 689ab0 
  5444e5:	mov    rsi,r9
  5444e8:	mov    rdx,r9
  5444eb:	call   QWORD PTR [rip+0x14c387]        # 690878 
  5444f1:	mov    rdi,QWORD PTR [rsp+0x30]
  5444f6:	lea    rcx,[rip+0x1455b3]        # 689ab0 
  5444fd:	mov    rsi,r9
  544500:	mov    rdx,r9
  544503:	call   QWORD PTR [rip+0x14c36f]        # 690878 
  544509:	mov    rdi,QWORD PTR [rsp+0x40]
  54450e:	lea    rcx,[rip+0x14559b]        # 689ab0 
  544515:	mov    rsi,r9
  544518:	mov    rdx,r9
  54451b:	call   QWORD PTR [rip+0x14c357]        # 690878 
  544521:	lea    rdx,[rip+0x1466b0]        # 68abd8 
  544528:	mov    esi,0x155
  54452d:	mov    rdi,r9
  544530:	call   QWORD PTR [rip+0x14c30a]        # 690840 
