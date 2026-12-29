
/workspace/scratch/batchlab/profile-on-views11:     file format elf64-x86-64


Disassembly of section .text:

0000000000551620 :
  551620:	push   rbp
  551621:	push   r15
  551623:	push   r14
  551625:	push   r13
  551627:	push   r12
  551629:	push   rbx
  55162a:	sub    rsp,0x28
  55162e:	mov    QWORD PTR [rsp+0x10],rdx
  551633:	xor    eax,eax
  551635:	mov    rdx,rcx
  551638:	sub    rdx,r8
  55163b:	cmovae rax,rdx
  55163f:	movabs rdx,0xaaaaaaaaaaaaaaab
  551649:	mul    rdx
  55164c:	shr    rdx,0x2
  551650:	lea    r8,[rdx+rdx*4]
  551654:	mov    r10,rcx
  551657:	sub    r10,r8
  55165a:	cmp    r10,rcx
  55165d:	ja     55184a 
  551663:	lea    r11,[rdx+rdx*1]
  551667:	cmp    r11,rcx
  55166a:	ja     551870 
  551670:	lea    rax,[rdx+rdx*2]
  551674:	mov    QWORD PTR [rsp],rax
  551678:	cmp    rax,rcx
  55167b:	ja     551862 
  551681:	lea    r12,[rdx*4+0x0]
  551689:	cmp    r12,rcx
  55168c:	ja     551868 
  551692:	mov    r13,r8
  551695:	sub    r13,rcx
  551698:	ja     55186d 
  55169e:	xor    eax,eax
  5516a0:	test   r10,r10
  5516a3:	je     551838 
  5516a9:	mov    QWORD PTR [rsp+0x18],r9
  5516ae:	mov    QWORD PTR [rsp+0x8],rdi
  5516b3:	mov    rax,QWORD PTR [rsp+0x10]
  5516b8:	add    r12,rax
  5516bb:	add    QWORD PTR [rsp],rax
  5516bf:	add    r11,rax
  5516c2:	mov    QWORD PTR [rsp+0x20],r11
  5516c7:	add    rdx,rax
  5516ca:	add    r8,rax
  5516cd:	mov    eax,DWORD PTR [rsi+0x218]
  5516d3:	mov    r11,QWORD PTR [rsi+0x208]
  5516da:	mov    ecx,0x1
  5516df:	xor    r9d,r9d
  5516e2:	xor    edi,edi
  5516e4:	xor    r15d,r15d
  5516e7:	xor    r10d,r10d
  5516ea:	xor    ebp,ebp
  5516ec:	xor    ebx,ebx
  5516ee:	xchg   ax,ax
  5516f0:	mov    r14,QWORD PTR [rsp+0x10]
  5516f5:	movzx  r14d,BYTE PTR [r14+rcx*1-0x1]
  5516fb:	movzx  r14d,WORD PTR [rsi+r14*2]
  551700:	mov    r9d,r9d
  551703:	add    r14,r11
  551706:	mov    r9d,DWORD PTR [r14+r9*4]
  55170a:	movzx  r14d,BYTE PTR [rdx+rcx*1-0x1]
  551710:	movzx  r14d,WORD PTR [rsi+r14*2]
  551715:	mov    edi,edi
  551717:	add    r14,r11
  55171a:	mov    edi,DWORD PTR [r14+rdi*4]
  55171e:	mov    r14,QWORD PTR [rsp+0x20]
  551723:	movzx  r14d,BYTE PTR [r14+rcx*1-0x1]
  551729:	movzx  r14d,WORD PTR [rsi+r14*2]
  55172e:	mov    r15d,r15d
  551731:	add    r14,r11
  551734:	mov    r15d,DWORD PTR [r14+r15*4]
  551738:	mov    r14,QWORD PTR [rsp]
  55173c:	movzx  r14d,BYTE PTR [r14+rcx*1-0x1]
  551742:	movzx  r14d,WORD PTR [rsi+r14*2]
  551747:	mov    r10d,r10d
  55174a:	add    r14,r11
  55174d:	mov    r10d,DWORD PTR [r14+r10*4]
  551751:	movzx  r14d,BYTE PTR [r12+rcx*1-0x1]
  551757:	movzx  r14d,WORD PTR [rsi+r14*2]
  55175c:	mov    ebp,ebp
  55175e:	add    r14,r11
  551761:	mov    ebp,DWORD PTR [r14+rbp*4]
  551765:	movzx  r14d,BYTE PTR [r8+rcx*1-0x1]
  55176b:	movzx  r14d,WORD PTR [rsi+r14*2]
  551770:	add    r14,r11
  551773:	mov    ebx,ebx
  551775:	mov    ebx,DWORD PTR [r14+rbx*4]
  551779:	cmp    r9d,eax
  55177c:	jae    5517b4 
  55177e:	cmp    edi,eax
  551780:	jae    5517b4 
  551782:	cmp    r15d,eax
  551785:	jae    5517b4 
  551787:	cmp    r10d,eax
  55178a:	jae    5517b4 
  55178c:	cmp    ebp,eax
  55178e:	jae    5517b4 
  551790:	cmp    ebx,eax
  551792:	jae    5517b4 
  551794:	lea    r14,[rcx+r13*1]
  551798:	inc    r14
  55179b:	inc    rcx
  55179e:	cmp    r14,0x1
  5517a2:	jne    5516f0 
  5517a8:	mov    rdi,QWORD PTR [rsp+0x8]
  5517ad:	xor    eax,eax
  5517af:	jmp    551838 
  5517b4:	mov    rsi,QWORD PTR [rsp+0x18]
  5517b9:	mov    rax,QWORD PTR [rsi]
  5517bc:	mov    edx,DWORD PTR [rax+0x218]
  5517c2:	cmp    r9d,edx
  5517c5:	jae    55180d 
  5517c7:	mov    eax,0x1
  5517cc:	cmp    edi,edx
  5517ce:	jae    551812 
  5517d0:	mov    eax,0x2
  5517d5:	mov    edi,r15d
  5517d8:	cmp    r15d,edx
  5517db:	jae    551812 
  5517dd:	mov    eax,0x3
  5517e2:	mov    edi,r10d
  5517e5:	cmp    r10d,edx
  5517e8:	jae    551812 
  5517ea:	mov    eax,0x4
  5517ef:	mov    edi,ebp
  5517f1:	cmp    ebp,edx
  5517f3:	jae    551812 
  5517f5:	mov    eax,0x5
  5517fa:	mov    edi,ebx
  5517fc:	cmp    ebx,edx
  5517fe:	jae    551812 
  551800:	lea    rdi,[rip+0x148061]        # 699868 
  551807:	call   QWORD PTR [rip+0x14f09b]        # 6a08a8 
  55180d:	xor    eax,eax
  55180f:	mov    edi,r9d
  551812:	mov    rdx,QWORD PTR [rsi+0x8]
  551816:	mov    rsi,QWORD PTR [rsi+0x10]
  55181a:	imul   rax,QWORD PTR [rsi]
  55181e:	add    rax,QWORD PTR [rdx]
  551821:	add    rax,rcx
  551824:	mov    rcx,QWORD PTR [rsp+0x8]
  551829:	mov    DWORD PTR [rcx+0x8],edi
  55182c:	mov    rdi,rcx
  55182f:	mov    QWORD PTR [rcx+0x10],rax
  551833:	mov    eax,0x1
  551838:	mov    QWORD PTR [rdi],rax
  55183b:	add    rsp,0x28
  55183f:	pop    rbx
  551840:	pop    r12
  551842:	pop    r13
  551844:	pop    r14
  551846:	pop    r15
  551848:	pop    rbp
  551849:	ret
  55184a:	lea    rax,[rip+0x148167]        # 6999b8 
  551851:	xor    edi,edi
  551853:	mov    rsi,r10
  551856:	mov    rdx,rcx
  551859:	mov    rcx,rax
  55185c:	call   QWORD PTR [rip+0x14ef06]        # 6a0768 
  551862:	mov    r11,QWORD PTR [rsp]
  551866:	jmp    551870 
  551868:	mov    r11,r12
  55186b:	jmp    551870 
  55186d:	mov    r11,r8
  551870:	lea    r8,[rip+0x148159]        # 6999d0 
  551877:	mov    rdi,r11
  55187a:	mov    rsi,rcx
  55187d:	mov    rdx,rcx
  551880:	mov    rcx,r8
  551883:	call   QWORD PTR [rip+0x14eedf]        # 6a0768 
