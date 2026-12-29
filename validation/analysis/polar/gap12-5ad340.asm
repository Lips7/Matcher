
/workspace/scratch/batchlab/profile-on-gap12:     file format elf64-x86-64


Disassembly of section .text:

00000000005ad340 :
  5ad340:	push   rbp
  5ad341:	push   r15
  5ad343:	push   r14
  5ad345:	push   rbx
  5ad346:	push   rax
  5ad347:	mov    r14,QWORD PTR [rdi]
  5ad34a:	mov    r11,QWORD PTR [rdi+0x8]
  5ad34e:	mov    rbx,QWORD PTR [rdi+0x10]
  5ad352:	mov    r8,QWORD PTR [rdi+0x18]
  5ad356:	lea    r10,[rdx+0x1]
  5ad35a:	mov    r9,QWORD PTR [rdi+0x20]
  5ad35e:	mov    rcx,QWORD PTR [rdi+0x28]
  5ad362:	mov    ebp,DWORD PTR [rsi]
  5ad364:	mov    eax,DWORD PTR [r14+0x218]
  5ad36b:	cmp    ebp,eax
  5ad36d:	jb     5ad3ac 
  5ad36f:	mov    r15,QWORD PTR [r8]
  5ad372:	add    r15,r10
  5ad375:	sub    r15,QWORD PTR [r9]
  5ad378:	jbe    5ad3ac 
  5ad37a:	mov    rdi,QWORD PTR [rcx+0x3ff0]
  5ad381:	mov    al,0x1
  5ad383:	cmp    rdi,0x155
  5ad38a:	je     5ad55d 
  5ad390:	jae    5ad568 
  5ad396:	mov    DWORD PTR [rcx+rdi*8],ebp
  5ad399:	mov    DWORD PTR [rcx+rdi*8+0x4],r15d
  5ad39e:	inc    QWORD PTR [rcx+0x3ff0]
  5ad3a5:	mov    eax,DWORD PTR [r14+0x218]
  5ad3ac:	mov    ebp,DWORD PTR [rsi+0x4]
  5ad3af:	cmp    ebp,eax
  5ad3b1:	jb     5ad405 
  5ad3b3:	mov    rdi,QWORD PTR [r11]
  5ad3b6:	mov    r15,QWORD PTR [rbx]
  5ad3b9:	sub    rdi,r15
  5ad3bc:	cmp    rdx,rdi
  5ad3bf:	jb     5ad405 
  5ad3c1:	add    r15,r10
  5ad3c4:	add    r15,QWORD PTR [r8]
  5ad3c7:	sub    r15,QWORD PTR [r9]
  5ad3ca:	jbe    5ad405 
  5ad3cc:	mov    rdi,QWORD PTR [rcx+0x3ff8]
  5ad3d3:	mov    al,0x1
  5ad3d5:	cmp    rdi,0x155
  5ad3dc:	je     5ad55d 
  5ad3e2:	jae    5ad568 
  5ad3e8:	mov    DWORD PTR [rcx+rdi*8+0xaa8],ebp
  5ad3ef:	mov    DWORD PTR [rcx+rdi*8+0xaac],r15d
  5ad3f7:	inc    QWORD PTR [rcx+0x3ff8]
  5ad3fe:	mov    eax,DWORD PTR [r14+0x218]
  5ad405:	mov    ebp,DWORD PTR [rsi+0x8]
  5ad408:	cmp    ebp,eax
  5ad40a:	jb     5ad45f 
  5ad40c:	mov    r15,QWORD PTR [r11]
  5ad40f:	mov    rdi,QWORD PTR [rbx]
  5ad412:	sub    r15,rdi
  5ad415:	cmp    rdx,r15
  5ad418:	jb     5ad45f 
  5ad41a:	lea    r15,[r10+rdi*2]
  5ad41e:	add    r15,QWORD PTR [r8]
  5ad421:	sub    r15,QWORD PTR [r9]
  5ad424:	jbe    5ad45f 
  5ad426:	mov    rdi,QWORD PTR [rcx+0x4000]
  5ad42d:	mov    al,0x1
  5ad42f:	cmp    rdi,0x155
  5ad436:	je     5ad55d 
  5ad43c:	jae    5ad568 
  5ad442:	mov    DWORD PTR [rcx+rdi*8+0x1550],ebp
  5ad449:	mov    DWORD PTR [rcx+rdi*8+0x1554],r15d
  5ad451:	inc    QWORD PTR [rcx+0x4000]
  5ad458:	mov    eax,DWORD PTR [r14+0x218]
  5ad45f:	mov    ebp,DWORD PTR [rsi+0xc]
  5ad462:	cmp    ebp,eax
  5ad464:	jb     5ad4bc 
  5ad466:	mov    r15,QWORD PTR [r11]
  5ad469:	mov    rdi,QWORD PTR [rbx]
  5ad46c:	sub    r15,rdi
  5ad46f:	cmp    rdx,r15
  5ad472:	jb     5ad4bc 
  5ad474:	lea    r15,[rdi+rdi*2]
  5ad478:	add    r15,r10
  5ad47b:	add    r15,QWORD PTR [r8]
  5ad47e:	sub    r15,QWORD PTR [r9]
  5ad481:	jbe    5ad4bc 
  5ad483:	mov    rdi,QWORD PTR [rcx+0x4008]
  5ad48a:	mov    al,0x1
  5ad48c:	cmp    rdi,0x155
  5ad493:	je     5ad55d 
  5ad499:	jae    5ad568 
  5ad49f:	mov    DWORD PTR [rcx+rdi*8+0x1ff8],ebp
  5ad4a6:	mov    DWORD PTR [rcx+rdi*8+0x1ffc],r15d
  5ad4ae:	inc    QWORD PTR [rcx+0x4008]
  5ad4b5:	mov    eax,DWORD PTR [r14+0x218]
  5ad4bc:	mov    ebp,DWORD PTR [rsi+0x10]
  5ad4bf:	cmp    ebp,eax
  5ad4c1:	jb     5ad50e 
  5ad4c3:	mov    r15,QWORD PTR [r11]
  5ad4c6:	mov    rdi,QWORD PTR [rbx]
  5ad4c9:	sub    r15,rdi
  5ad4cc:	cmp    rdx,r15
  5ad4cf:	jb     5ad50e 
  5ad4d1:	lea    r15,[r10+rdi*4]
  5ad4d5:	add    r15,QWORD PTR [r8]
  5ad4d8:	sub    r15,QWORD PTR [r9]
  5ad4db:	jbe    5ad50e 
  5ad4dd:	mov    rdi,QWORD PTR [rcx+0x4010]
  5ad4e4:	mov    al,0x1
  5ad4e6:	cmp    rdi,0x155
  5ad4ed:	je     5ad55d 
  5ad4ef:	jae    5ad568 
  5ad4f1:	mov    DWORD PTR [rcx+rdi*8+0x2aa0],ebp
  5ad4f8:	mov    DWORD PTR [rcx+rdi*8+0x2aa4],r15d
  5ad500:	inc    QWORD PTR [rcx+0x4010]
  5ad507:	mov    eax,DWORD PTR [r14+0x218]
  5ad50e:	mov    esi,DWORD PTR [rsi+0x14]
  5ad511:	cmp    esi,eax
  5ad513:	jb     5ad55b 
  5ad515:	mov    rdi,QWORD PTR [r11]
  5ad518:	mov    rax,QWORD PTR [rbx]
  5ad51b:	sub    rdi,rax
  5ad51e:	cmp    rdx,rdi
  5ad521:	jb     5ad55b 
  5ad523:	lea    rdx,[rax+rax*4]
  5ad527:	add    rdx,r10
  5ad52a:	add    rdx,QWORD PTR [r8]
  5ad52d:	sub    rdx,QWORD PTR [r9]
  5ad530:	jbe    5ad55b 
  5ad532:	mov    rdi,QWORD PTR [rcx+0x4018]
  5ad539:	mov    al,0x1
  5ad53b:	cmp    rdi,0x155
  5ad542:	je     5ad55d 
  5ad544:	jae    5ad568 
  5ad546:	mov    DWORD PTR [rcx+rdi*8+0x3548],esi
  5ad54d:	mov    DWORD PTR [rcx+rdi*8+0x354c],edx
  5ad554:	inc    QWORD PTR [rcx+0x4018]
  5ad55b:	xor    eax,eax
  5ad55d:	add    rsp,0x8
  5ad561:	pop    rbx
  5ad562:	pop    r14
  5ad564:	pop    r15
  5ad566:	pop    rbp
  5ad567:	ret
  5ad568:	lea    rdx,[rip+0xecbc9]        # 69a138 
  5ad56f:	mov    esi,0x155
  5ad574:	call   QWORD PTR [rip+0xf2856]        # 69fdd0 
