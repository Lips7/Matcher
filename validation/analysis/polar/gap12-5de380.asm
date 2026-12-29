
/workspace/scratch/batchlab/profile-on-gap12:     file format elf64-x86-64


Disassembly of section .text:

00000000005de380 :
  5de380:	sub    rsp,0x58
  5de384:	mov    r8,rcx
  5de387:	mov    QWORD PTR [rsp+0x8],rsi
  5de38c:	mov    rcx,rdx
  5de38f:	sub    rcx,rsi
  5de392:	cmp    rcx,0x40
  5de396:	jae    5de39f 
  5de398:	xor    eax,eax
  5de39a:	add    rsp,0x58
  5de39e:	ret
  5de39f:	mov    rax,rsi
  5de3a2:	mov    rcx,QWORD PTR [rdi+0x18]
  5de3a6:	xor    esi,esi
  5de3a8:	sub    rax,rcx
  5de3ab:	cmovae rsi,rax
  5de3af:	mov    QWORD PTR [rsp+0x10],rsi
  5de3b4:	xorps  xmm0,xmm0
  5de3b7:	movups XMMWORD PTR [r8+0x4010],xmm0
  5de3bf:	movups XMMWORD PTR [r8+0x4000],xmm0
  5de3c7:	movups XMMWORD PTR [r8+0x3ff0],xmm0
  5de3cf:	mov    rax,QWORD PTR [rdi+0x10]
  5de3d3:	mov    r9,rdx
  5de3d6:	sub    r9,rsi
  5de3d9:	jb     5de484 
  5de3df:	cmp    rdx,rax
  5de3e2:	ja     5de484 
  5de3e8:	add    rsi,QWORD PTR [rdi+0x8]
  5de3ec:	xor    eax,eax
  5de3ee:	mov    rdx,r9
  5de3f1:	sub    rdx,rcx
  5de3f4:	cmovae rax,rdx
  5de3f8:	movabs rdx,0xaaaaaaaaaaaaaaab
  5de402:	mul    rdx
  5de405:	shr    rdx,0x2
  5de409:	lea    rax,[rdx+rdx*4]
  5de40d:	mov    r10,r9
  5de410:	sub    r10,rax
  5de413:	mov    QWORD PTR [rsp+0x18],rdx
  5de418:	mov    QWORD PTR [rsp+0x20],r10
  5de41d:	mov    rdi,QWORD PTR [rdi]
  5de420:	mov    QWORD PTR [rsp+0x28],rdi
  5de425:	lea    rax,[rsp+0x20]
  5de42a:	mov    QWORD PTR [rsp+0x30],rax
  5de42f:	lea    rax,[rsp+0x18]
  5de434:	mov    QWORD PTR [rsp+0x38],rax
  5de439:	lea    rax,[rsp+0x10]
  5de43e:	mov    QWORD PTR [rsp+0x40],rax
  5de443:	lea    rax,[rsp+0x8]
  5de448:	mov    QWORD PTR [rsp+0x48],rax
  5de44d:	mov    QWORD PTR [rsp+0x50],r8
  5de452:	mov    eax,DWORD PTR [rdi+0x218]
  5de458:	lea    edx,[rax-0x1]
  5de45b:	xor    eax,edx
  5de45d:	lea    r8,[rsp+0x28]
  5de462:	cmp    eax,edx
  5de464:	jbe    5de475 
  5de466:	mov    rdx,r9
  5de469:	call   54ffe0 
  5de46e:	xor    al,0x1
  5de470:	add    rsp,0x58
  5de474:	ret
  5de475:	mov    rdx,r9
  5de478:	call   54f8c0 
  5de47d:	xor    al,0x1
  5de47f:	add    rsp,0x58
  5de483:	ret
  5de484:	lea    rcx,[rip+0xbc825]        # 69acb0 
  5de48b:	mov    rdi,rsi
  5de48e:	mov    rsi,rdx
  5de491:	mov    rdx,rax
  5de494:	call   QWORD PTR [rip+0xc196e]        # 69fe08 
