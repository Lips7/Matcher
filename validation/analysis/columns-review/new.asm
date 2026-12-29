
/workspace/scratch/batchlab/profile-on-columns12:     file format el


Disassembly of section .text:

0000000000544540 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5lanes10
  544540:	push   rbp
  544541:	push   r15
  544543:	push   r14
  544545:	push   r13
  544547:	push   r12
  544549:	push   rbx
  54454a:	sub    rsp,0x28
  54454e:	mov    r10,rdx
  544551:	xor    eax,eax
  544553:	sub    rdx,rcx
  544556:	cmovae rax,rdx
  54455a:	movabs rcx,0xaaaaaaaaaaaaaaab
  544564:	mul    rcx
  544567:	shr    rdx,0x2
  54456b:	lea    r9,[rdx+rdx*4]
  54456f:	mov    rax,r10
  544572:	mov    QWORD PTR [rsp+0x8],r9
  544577:	sub    rax,r9
  54457a:	cmp    rax,r10
  54457d:	ja     54476d <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  544583:	lea    r9,[rdx+rdx*1]
  544587:	cmp    r9,r10
  54458a:	ja     54478d <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  544590:	lea    r9,[rdx+rdx*2]
  544594:	mov    QWORD PTR [rsp],r9
  544598:	cmp    r9,r10
  54459b:	ja     544782 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  5445a1:	lea    r9,[rdx*4+0x0]
  5445a9:	cmp    r9,r10
  5445ac:	ja     54478d <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  5445b2:	lea    rcx,[rdx+rdx*4]
  5445b6:	sub    rcx,r10
  5445b9:	mov    QWORD PTR [rsp+0x20],rcx
  5445be:	ja     544788 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  5445c4:	mov    QWORD PTR [rsp+0x18],rdx
  5445c9:	test   rax,rax
  5445cc:	je     54475e <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  5445d2:	mov    r10d,DWORD PTR [rdi+0x218]
  5445d9:	mov    rbx,QWORD PTR [r8+0x10]
  5445dd:	mov    rax,QWORD PTR [r8]
  5445e0:	mov    QWORD PTR [rsp+0x10],rax
  5445e5:	mov    rdx,QWORD PTR [r8+0x8]
  5445e9:	mov    r15,QWORD PTR [rdi+0x208]
  5445f0:	xor    r12d,r12d
  5445f3:	xor    ebp,ebp
  5445f5:	xor    r13d,r13d
  5445f8:	xor    r14d,r14d
  5445fb:	xor    ecx,ecx
  5445fd:	xor    r9d,r9d
  544600:	xor    r11d,r11d
  544603:	jmp    54462f <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  544605:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  544610:	mov    DWORD PTR [rdx+rax*4+0x30c0],r11d
  544618:	inc    QWORD PTR [rbx]
  54461b:	inc    r12
  54461e:	inc    rsi
  544621:	mov    rax,QWORD PTR [rsp+0x20]
  544626:	add    rax,r12
  544629:	je     54475e <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  54462f:	movzx  eax,BYTE PTR [rsi]
  544632:	movzx  eax,WORD PTR [rdi+rax*2]
  544636:	mov    ebp,ebp
  544638:	add    rax,r15
  54463b:	mov    ebp,DWORD PTR [rax+rbp*4]
  54463e:	mov    r8,QWORD PTR [rsp+0x18]
  544643:	movzx  eax,BYTE PTR [rsi+r8*1]
  544648:	movzx  eax,WORD PTR [rdi+rax*2]
  54464c:	mov    r13d,r13d
  54464f:	add    rax,r15
  544652:	mov    r13d,DWORD PTR [rax+r13*4]
  544656:	movzx  eax,BYTE PTR [rsi+r8*2]
  54465b:	movzx  eax,WORD PTR [rdi+rax*2]
  54465f:	mov    r14d,r14d
  544662:	add    rax,r15
  544665:	mov    r14d,DWORD PTR [rax+r14*4]
  544669:	lea    rax,[r8+r8*2]
  54466d:	movzx  eax,BYTE PTR [rsi+rax*1]
  544671:	movzx  eax,WORD PTR [rdi+rax*2]
  544675:	mov    ecx,ecx
  544677:	add    rax,r15
  54467a:	mov    ecx,DWORD PTR [rax+rcx*4]
  54467d:	movzx  eax,BYTE PTR [rsi+r8*4]
  544682:	movzx  eax,WORD PTR [rdi+rax*2]
  544686:	mov    r9d,r9d
  544689:	add    rax,r15
  54468c:	mov    r9d,DWORD PTR [rax+r9*4]
  544690:	lea    rax,[r8+r8*4]
  544694:	movzx  eax,BYTE PTR [rsi+rax*1]
  544698:	movzx  eax,WORD PTR [rdi+rax*2]
  54469c:	add    rax,r15
  54469f:	mov    r11d,r11d
  5446a2:	mov    r11d,DWORD PTR [rax+r11*4]
  5446a6:	cmp    ebp,r10d
  5446a9:	jae    5446c8 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  5446ab:	cmp    r13d,r10d
  5446ae:	jae    5446c8 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  5446b0:	cmp    r14d,r10d
  5446b3:	jae    5446c8 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  5446b5:	cmp    ecx,r10d
  5446b8:	jae    5446c8 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  5446ba:	cmp    r9d,r10d
  5446bd:	jae    5446c8 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  5446bf:	cmp    r11d,r10d
  5446c2:	jb     54461b <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  5446c8:	mov    rax,QWORD PTR [rbx]
  5446cb:	cmp    rax,0x26f
  5446d1:	ja     5447a3 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  5446d7:	mov    r8,QWORD PTR [rsp+0x10]
  5446dc:	mov    WORD PTR [r8+rax*2],r12w
  5446e1:	mov    rax,QWORD PTR [rbx]
  5446e4:	cmp    rax,0x270
  5446ea:	jae    544749 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  5446ec:	mov    DWORD PTR [rdx+rax*4],ebp
  5446ef:	mov    rax,QWORD PTR [rbx]
  5446f2:	cmp    rax,0x26f
  5446f8:	ja     544749 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  5446fa:	mov    DWORD PTR [rdx+rax*4+0x9c0],r13d
  544702:	mov    rax,QWORD PTR [rbx]
  544705:	cmp    rax,0x26f
  54470b:	ja     544749 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  54470d:	mov    DWORD PTR [rdx+rax*4+0x1380],r14d
  544715:	mov    rax,QWORD PTR [rbx]
  544718:	cmp    rax,0x26f
  54471e:	ja     544749 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  544720:	mov    DWORD PTR [rdx+rax*4+0x1d40],ecx
  544727:	mov    rax,QWORD PTR [rbx]
  54472a:	cmp    rax,0x26f
  544730:	ja     544749 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  544732:	mov    DWORD PTR [rdx+rax*4+0x2700],r9d
  54473a:	mov    rax,QWORD PTR [rbx]
  54473d:	cmp    rax,0x270
  544743:	jb     544610 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  544749:	lea    rdx,[rip+0x145c48]        # 68a398 <anon.ef50e4dc24
  544750:	mov    esi,0x270
  544755:	mov    rdi,rax
  544758:	call   QWORD PTR [rip+0x14c0e2]        # 690840 <_DYNAMIC+
  54475e:	add    rsp,0x28
  544762:	pop    rbx
  544763:	pop    r12
  544765:	pop    r13
  544767:	pop    r14
  544769:	pop    r15
  54476b:	pop    rbp
  54476c:	ret
  54476d:	lea    rcx,[rip+0x145324]        # 689a98 <anon.ef50e4dc24
  544774:	xor    edi,edi
  544776:	mov    rsi,rax
  544779:	mov    rdx,r10
  54477c:	call   QWORD PTR [rip+0x14c0f6]        # 690878 <_DYNAMIC+
  544782:	mov    r9,QWORD PTR [rsp]
  544786:	jmp    54478d <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  544788:	mov    r9,QWORD PTR [rsp+0x8]
  54478d:	lea    rcx,[rip+0x14531c]        # 689ab0 <anon.ef50e4dc24
  544794:	mov    rdi,r9
  544797:	mov    rsi,r10
  54479a:	mov    rdx,r10
  54479d:	call   QWORD PTR [rip+0x14c0d5]        # 690878 <_DYNAMIC+
  5447a3:	lea    rdx,[rip+0x145bd6]        # 68a380 <anon.ef50e4dc24
  5447aa:	mov    esi,0x270
  5447af:	mov    rdi,rax
  5447b2:	call   QWORD PTR [rip+0x14c088]        # 690840 <_DYNAMIC+
