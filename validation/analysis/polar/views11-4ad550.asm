
/workspace/scratch/batchlab/profile-on-views11:     file format elf64-x86-64


Disassembly of section .text:

00000000004ad550 :
  4ad550:	push   rbp
  4ad551:	push   r15
  4ad553:	push   r14
  4ad555:	push   r13
  4ad557:	push   r12
  4ad559:	push   rbx
  4ad55a:	sub    rsp,0x248
  4ad561:	mov    rbx,rcx
  4ad564:	mov    rbp,rdx
  4ad567:	mov    r15,rdi
  4ad56a:	mov    QWORD PTR [rsp+0xa8],r8
  4ad572:	mov    QWORD PTR [rsp+0x120],r8
  4ad57a:	mov    QWORD PTR [rsp+0x138],r9
  4ad582:	mov    QWORD PTR [rsp+0x128],r9
  4ad58a:	mov    QWORD PTR [rsp+0xc0],rdi
  4ad592:	mov    DWORD PTR [rsp+0xc8],0x0
  4ad59d:	mov    QWORD PTR [rsp+0xd0],rdi
  4ad5a5:	mov    DWORD PTR [rsp+0xd8],0x0
  4ad5b0:	mov    QWORD PTR [rsp+0xe0],rdi
  4ad5b8:	mov    DWORD PTR [rsp+0xe8],0x0
  4ad5c3:	mov    QWORD PTR [rsp+0xf0],rdi
  4ad5cb:	mov    DWORD PTR [rsp+0xf8],0x0
  4ad5d6:	pxor   xmm0,xmm0
  4ad5da:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4ad5e3:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4ad5ec:	mov    QWORD PTR [rsp+0x18],0x1
  4ad5f5:	mov    QWORD PTR [rsp+0x20],0x0
  4ad5fe:	mov    QWORD PTR [rsp+0x28],0x1
  4ad607:	mov    QWORD PTR [rsp+0x30],0x0
  4ad610:	mov    QWORD PTR [rsp+0x38],0x1
  4ad619:	mov    QWORD PTR [rsp+0x40],0x0
  4ad622:	mov    QWORD PTR [rsp+0x48],0x1
  4ad62b:	mov    QWORD PTR [rsp+0x50],0x0
  4ad634:	mov    r13,rcx
  4ad637:	shl    r13,0x4
  4ad63b:	add    r13,rdx
  4ad63e:	xor    r11d,r11d
  4ad641:	mov    QWORD PTR [rsp+0xa0],rdx
  4ad649:	mov    DWORD PTR [rsp+0x74],esi
  4ad64d:	mov    QWORD PTR [rsp+0x130],r13
  4ad655:	test   sil,0x1
  4ad659:	je     4ad890 
  4ad65f:	mov    eax,0x4
  4ad664:	xor    r12d,r12d
  4ad667:	movabs rsi,0x8080808080808080
  4ad671:	lea    r8,[r12*8+0x4]
  4ad679:	inc    r12
  4ad67c:	neg    rax
  4ad67f:	nop
  4ad680:	cmp    QWORD PTR [rsp+r8*2+0x18],0x0
  4ad686:	je     4ad6b3 
  4ad688:	add    r8,0x8
  4ad68c:	lea    rcx,[rax+r12*1]
  4ad690:	inc    rcx
  4ad693:	inc    r12
  4ad696:	cmp    rcx,0x1
  4ad69a:	jne    4ad680 
  4ad69c:	jmp    4ad970 
  4ad6a1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad6b0:	inc    r11
  4ad6b3:	cmp    rbp,r13
  4ad6b6:	je     4ae06e 
  4ad6bc:	mov    rax,rbp
  4ad6bf:	add    rbp,0x10
  4ad6c3:	mov    rcx,QWORD PTR [rax+0x8]
  4ad6c7:	lea    rdx,[rcx-0x1]
  4ad6cb:	cmp    rdx,0xffe
  4ad6d2:	ja     4ad6b0 
  4ad6d4:	mov    rdi,QWORD PTR [rax]
  4ad6d7:	cmp    BYTE PTR [rdi],0x0
  4ad6da:	js     4ad87e 
  4ad6e0:	mov    r14,r11
  4ad6e3:	mov    edx,ecx
  4ad6e5:	and    edx,0xfc0
  4ad6eb:	lea    r9,[rdi+rdx*1]
  4ad6ef:	test   rdx,rdx
  4ad6f2:	je     4ad742 
  4ad6f4:	xor    eax,eax
  4ad6f6:	cs nop WORD PTR [rax+rax*1+0x0]
  4ad700:	lea    r10,[rdi+rax*1]
  4ad704:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4ad709:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4ad70f:	por    xmm1,xmm0
  4ad713:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4ad719:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4ad71f:	por    xmm2,xmm0
  4ad723:	por    xmm2,xmm1
  4ad727:	pmovmskb r11d,xmm2
  4ad72c:	test   r11d,r11d
  4ad72f:	jne    4ad820 
  4ad735:	add    rax,0x40
  4ad739:	add    r10,0x40
  4ad73d:	cmp    r10,r9
  4ad740:	jne    4ad700 
  4ad742:	mov    rax,rcx
  4ad745:	and    rax,0x38
  4ad749:	mov    r11,r14
  4ad74c:	je     4ad773 
  4ad74e:	xor    r10d,r10d
  4ad751:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad760:	test   QWORD PTR [r9+r10*1],rsi
  4ad764:	jne    4ad7f7 
  4ad76a:	add    r10,0x8
  4ad76e:	cmp    rax,r10
  4ad771:	jne    4ad760 
  4ad773:	mov    r10d,ecx
  4ad776:	and    r10d,0x7
  4ad77a:	je     4ad6b0 
  4ad780:	cmp    BYTE PTR [r9+rax*1],0x0
  4ad785:	js     4ad7f7 
  4ad787:	cmp    r10d,0x1
  4ad78b:	je     4ad6b0 
  4ad791:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4ad797:	js     4ad7f7 
  4ad799:	cmp    r10d,0x2
  4ad79d:	je     4ad6b0 
  4ad7a3:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4ad7a9:	js     4ad7f7 
  4ad7ab:	cmp    r10d,0x3
  4ad7af:	je     4ad6b0 
  4ad7b5:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4ad7bb:	js     4ad7f7 
  4ad7bd:	cmp    r10d,0x4
  4ad7c1:	je     4ad6b0 
  4ad7c7:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4ad7cd:	js     4ad7f7 
  4ad7cf:	cmp    r10d,0x5
  4ad7d3:	je     4ad6b0 
  4ad7d9:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4ad7df:	js     4ad7f7 
  4ad7e1:	cmp    r10d,0x6
  4ad7e5:	je     4ad6b0 
  4ad7eb:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4ad7f1:	jns    4ad6b0 
  4ad7f7:	test   rdx,rdx
  4ad7fa:	je     4ad80b 
  4ad7fc:	cmp    rdx,rcx
  4ad7ff:	je     4ad80b 
  4ad801:	cmp    BYTE PTR [r9],0xc0
  4ad805:	jl     4ae316 
  4ad80b:	and    ecx,0x3f
  4ad80e:	mov    r10,r9
  4ad811:	jmp    4ad841 
  4ad813:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad820:	test   rax,rax
  4ad823:	mov    r11,r14
  4ad826:	je     4ad83e 
  4ad828:	cmp    rcx,rax
  4ad82b:	jbe    4ad838 
  4ad82d:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4ad831:	jge    4ad83e 
  4ad833:	jmp    4ae303 
  4ad838:	jne    4ae303 
  4ad83e:	sub    rcx,rax
  4ad841:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4ad84d:	mov    QWORD PTR [rsp+r12*8+0xf8],r11
  4ad855:	inc    r11
  4ad858:	mov    QWORD PTR [rsp+r8*2+0x10],r10
  4ad85d:	mov    QWORD PTR [rsp+r8*2+0x18],rcx
  4ad862:	cmp    r12,0x5
  4ad866:	mov    eax,0x4
  4ad86b:	cmovae rax,r12
  4ad86f:	cmp    r12,0x3
  4ad873:	jbe    4ad671 
  4ad879:	jmp    4ad970 
  4ad87e:	mov    r10,rdi
  4ad881:	jmp    4ad841 
  4ad883:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad890:	mov    edx,0x4
  4ad895:	xor    eax,eax
  4ad897:	lea    rcx,[rax*8+0x4]
  4ad89f:	inc    rax
  4ad8a2:	neg    rdx
  4ad8a5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad8b0:	cmp    QWORD PTR [rsp+rcx*2+0x18],0x0
  4ad8b6:	je     4ad8e0 
  4ad8b8:	add    rcx,0x8
  4ad8bc:	lea    rdi,[rdx+rax*1]
  4ad8c0:	inc    rdi
  4ad8c3:	inc    rax
  4ad8c6:	cmp    rdi,0x1
  4ad8ca:	jne    4ad8b0 
  4ad8cc:	jmp    4ad970 
  4ad8d1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad8e0:	cmp    rbp,r13
  4ad8e3:	je     4ae06e 
  4ad8e9:	mov    r9,r11
  4ad8ec:	mov    rdi,rbp
  4ad8ef:	nop
  4ad8f0:	mov    rdx,QWORD PTR [rdi+0x8]
  4ad8f4:	lea    r8,[rdx-0x1]
  4ad8f8:	cmp    r8,0xffe
  4ad8ff:	jbe    4ad920 
  4ad901:	add    rdi,0x10
  4ad905:	inc    r9
  4ad908:	cmp    rdi,r13
  4ad90b:	jne    4ad8f0 
  4ad90d:	jmp    4ae06e 
  4ad912:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad920:	mov    r8,QWORD PTR [rdi]
  4ad923:	lea    r11,[r9+0x1]
  4ad927:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4ad932:	mov    QWORD PTR [rsp+rax*8+0xf8],r9
  4ad93a:	mov    QWORD PTR [rsp+rcx*2+0x10],r8
  4ad93f:	mov    QWORD PTR [rsp+rcx*2+0x18],rdx
  4ad944:	cmp    rax,0x5
  4ad948:	mov    edx,0x4
  4ad94d:	cmovae rdx,rax
  4ad951:	lea    rbp,[rdi+0x10]
  4ad955:	cmp    rax,0x3
  4ad959:	jbe    4ad897 
  4ad95f:	inc    r9
  4ad962:	add    rdi,0x10
  4ad966:	mov    r11,r9
  4ad969:	mov    rbp,rdi
  4ad96c:	nop    DWORD PTR [rax+0x0]
  4ad970:	mov    r14,QWORD PTR [rsp+0x18]
  4ad975:	mov    rdx,QWORD PTR [rsp+0x20]
  4ad97a:	mov    r12,QWORD PTR [rsp+0x28]
  4ad97f:	mov    r8,QWORD PTR [rsp+0x30]
  4ad984:	mov    r9,QWORD PTR [rsp+0x38]
  4ad989:	mov    rdi,QWORD PTR [rsp+0x40]
  4ad98e:	mov    rax,QWORD PTR [rsp+0x48]
  4ad993:	mov    QWORD PTR [rsp+0x98],rax
  4ad99b:	cmp    rdx,r8
  4ad99e:	mov    rsi,r8
  4ad9a1:	cmovb  rsi,rdx
  4ad9a5:	mov    rcx,QWORD PTR [rsp+0x50]
  4ad9aa:	cmp    rsi,rdi
  4ad9ad:	mov    QWORD PTR [rsp+0x10],rdi
  4ad9b2:	cmovae rsi,rdi
  4ad9b6:	cmp    rsi,rcx
  4ad9b9:	cmovae rsi,rcx
  4ad9bd:	test   rsi,rsi
  4ad9c0:	mov    QWORD PTR [rsp+0x60],r9
  4ad9c5:	je     4adea0 
  4ad9cb:	mov    QWORD PTR [rsp+0x8],r8
  4ad9d0:	mov    QWORD PTR [rsp+0x148],rbp
  4ad9d8:	mov    QWORD PTR [rsp+0x150],r11
  4ad9e0:	mov    r10d,DWORD PTR [rsp+0xc8]
  4ad9e8:	mov    rdi,QWORD PTR [rsp+0x100]
  4ad9f0:	mov    r8,QWORD PTR [rsp+0x108]
  4ad9f8:	mov    r11,rdi
  4ad9fb:	shl    r11,0x4
  4ad9ff:	mov    rax,QWORD PTR [rsp+0xa0]
  4ada07:	add    r11,rax
  4ada0a:	mov    QWORD PTR [rsp+0x1a8],r11
  4ada12:	mov    r11,r8
  4ada15:	shl    r11,0x4
  4ada19:	add    r11,rax
  4ada1c:	mov    QWORD PTR [rsp+0x1a0],r11
  4ada24:	mov    r11,QWORD PTR [rsp+0x110]
  4ada2c:	mov    r13,r11
  4ada2f:	shl    r13,0x4
  4ada33:	add    r13,rax
  4ada36:	mov    QWORD PTR [rsp+0x188],r13
  4ada3e:	mov    r13,QWORD PTR [rsp+0x118]
  4ada46:	mov    rbp,r13
  4ada49:	shl    rbp,0x4
  4ada4d:	add    rbp,rax
  4ada50:	mov    QWORD PTR [rsp+0x170],rbp
  4ada58:	mov    QWORD PTR [rsp+0x58],rdi
  4ada5d:	lea    rdi,[rdi+rdi*2]
  4ada61:	shl    rdi,0x6
  4ada65:	mov    rax,QWORD PTR [rsp+0x138]
  4ada6d:	add    rdi,rax
  4ada70:	mov    QWORD PTR [rsp+0x190],rdi
  4ada78:	mov    QWORD PTR [rsp+0x1b0],r8
  4ada80:	lea    rdi,[r8+r8*2]
  4ada84:	shl    rdi,0x6
  4ada88:	add    rdi,rax
  4ada8b:	mov    QWORD PTR [rsp+0x178],rdi
  4ada93:	mov    QWORD PTR [rsp+0x198],r11
  4ada9b:	lea    rdi,[r11+r11*2]
  4ada9f:	shl    rdi,0x6
  4adaa3:	add    rdi,rax
  4adaa6:	mov    QWORD PTR [rsp+0x168],rdi
  4adaae:	mov    QWORD PTR [rsp+0x180],r13
  4adab6:	lea    rdi,[r13*2+0x0]
  4adabe:	add    rdi,r13
  4adac1:	shl    rdi,0x6
  4adac5:	add    rdi,rax
  4adac8:	mov    QWORD PTR [rsp+0x160],rdi
  4adad0:	mov    QWORD PTR [rsp+0x140],rsi
  4adad8:	neg    rsi
  4adadb:	mov    QWORD PTR [rsp+0x1b8],rsi
  4adae3:	neg    ecx
  4adae5:	movzx  eax,cx
  4adae8:	mov    QWORD PTR [rsp+0x158],rax
  4adaf0:	mov    r11d,DWORD PTR [rsp+0xd8]
  4adaf8:	mov    ebp,DWORD PTR [rsp+0xe8]
  4adaff:	mov    r8d,DWORD PTR [rsp+0xf8]
  4adb07:	mov    rsi,QWORD PTR [r15+0x208]
  4adb0e:	mov    rcx,rdx
  4adb11:	mov    edx,DWORD PTR [r15+0x218]
  4adb18:	mov    edi,0x1
  4adb1d:	mov    QWORD PTR [rsp+0x78],r9
  4adb22:	mov    QWORD PTR [rsp+0x80],r12
  4adb2a:	mov    QWORD PTR [rsp+0x1c0],r14
  4adb32:	mov    QWORD PTR [rsp+0x88],r14
  4adb3a:	mov    QWORD PTR [rsp+0x90],rcx
  4adb42:	mov    QWORD PTR [rsp+0xb0],rcx
  4adb4a:	mov    rax,QWORD PTR [rsp+0xa8]
  4adb52:	mov    r13,r9
  4adb55:	mov    QWORD PTR [rsp+0x68],r12
  4adb5a:	jmp    4adb84 
  4adb5c:	nop    DWORD PTR [rax+0x0]
  4adb60:	test   r9b,r9b
  4adb63:	jne    4adf3f 
  4adb69:	mov    rcx,QWORD PTR [rsp+0x1b8]
  4adb71:	add    rcx,rdi
  4adb74:	inc    rcx
  4adb77:	inc    rdi
  4adb7a:	cmp    rcx,0x1
  4adb7e:	je     4adef0 
  4adb84:	mov    rcx,QWORD PTR [rsp+0x1c0]
  4adb8c:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4adb91:	movzx  ecx,WORD PTR [r15+rcx*2]
  4adb96:	mov    r9d,r10d
  4adb99:	add    rcx,rsi
  4adb9c:	mov    r10d,DWORD PTR [rcx+r9*4]
  4adba0:	movzx  ecx,BYTE PTR [r12+rdi*1-0x1]
  4adba6:	movzx  ecx,WORD PTR [r15+rcx*2]
  4adbab:	mov    r9d,r11d
  4adbae:	add    rcx,rsi
  4adbb1:	mov    r11d,DWORD PTR [rcx+r9*4]
  4adbb5:	movzx  ecx,BYTE PTR [r13+rdi*1-0x1]
  4adbbb:	movzx  ecx,WORD PTR [r15+rcx*2]
  4adbc0:	mov    r9d,ebp
  4adbc3:	add    rcx,rsi
  4adbc6:	mov    ebp,DWORD PTR [rcx+r9*4]
  4adbca:	mov    rcx,QWORD PTR [rsp+0x98]
  4adbd2:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4adbd7:	movzx  ecx,WORD PTR [r15+rcx*2]
  4adbdc:	mov    r8d,r8d
  4adbdf:	add    rcx,rsi
  4adbe2:	mov    r8d,DWORD PTR [rcx+r8*4]
  4adbe6:	cmp    r8d,edx
  4adbe9:	jae    4adc00 
  4adbeb:	cmp    ebp,edx
  4adbed:	jae    4adc00 
  4adbef:	cmp    r10d,edx
  4adbf2:	jae    4adc00 
  4adbf4:	cmp    r11d,edx
  4adbf7:	jb     4adb69 
  4adbfd:	nop    DWORD PTR [rax]
  4adc00:	cmp    r10d,edx
  4adc03:	jae    4adc20 
  4adc05:	xor    r9d,r9d
  4adc08:	cmp    r11d,DWORD PTR [r15+0x218]
  4adc0f:	jae    4adcbf 
  4adc15:	jmp    4add35 
  4adc1a:	nop    WORD PTR [rax+rax*1+0x0]
  4adc20:	mov    r14,QWORD PTR [rsp+0x58]
  4adc25:	cmp    r14,rbx
  4adc28:	jae    4ae2de 
  4adc2e:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4adc36:	mov    r9,QWORD PTR [rcx+0x8]
  4adc3a:	mov    rcx,QWORD PTR [rax+r14*8]
  4adc3e:	lea    r12,[rcx+0x1]
  4adc42:	mov    QWORD PTR [rax+r14*8],r12
  4adc46:	cmp    rcx,0x18
  4adc4a:	jae    4ae2c4 
  4adc50:	sub    r9d,DWORD PTR [rsp+0xb0]
  4adc58:	add    r9d,edi
  4adc5b:	mov    r14,QWORD PTR [rsp+0x190]
  4adc63:	mov    DWORD PTR [r14+rcx*8],r10d
  4adc67:	mov    WORD PTR [r14+rcx*8+0x4],r9w
  4adc6d:	cmp    r12,0x18
  4adc71:	jne    4adcae 
  4adc73:	mov    r9b,0x1
  4adc76:	mov    ecx,0x1
  4adc7b:	mov    QWORD PTR [rsp+0x88],rcx
  4adc83:	mov    QWORD PTR [rsp+0x90],0x0
  4adc8f:	mov    QWORD PTR [rsp+0xb0],0x0
  4adc9b:	mov    r12,QWORD PTR [rsp+0x68]
  4adca0:	cmp    r11d,DWORD PTR [r15+0x218]
  4adca7:	jae    4adcbf 
  4adca9:	jmp    4add35 
  4adcae:	xor    r9d,r9d
  4adcb1:	mov    r12,QWORD PTR [rsp+0x68]
  4adcb6:	cmp    r11d,DWORD PTR [r15+0x218]
  4adcbd:	jb     4add35 
  4adcbf:	mov    r14,QWORD PTR [rsp+0x1b0]
  4adcc7:	cmp    r14,rbx
  4adcca:	jae    4ae2d9 
  4adcd0:	mov    rcx,QWORD PTR [rsp+0x1a0]
  4adcd8:	mov    r13,QWORD PTR [rcx+0x8]
  4adcdc:	mov    rcx,QWORD PTR [rax+r14*8]
  4adce0:	lea    r12,[rcx+0x1]
  4adce4:	mov    QWORD PTR [rax+r14*8],r12
  4adce8:	cmp    rcx,0x17
  4adcec:	ja     4ae2c4 
  4adcf2:	sub    r13d,DWORD PTR [rsp+0x8]
  4adcf7:	add    r13d,edi
  4adcfa:	mov    r14,QWORD PTR [rsp+0x178]
  4add02:	mov    DWORD PTR [r14+rcx*8],r11d
  4add06:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4add0c:	cmp    r12,0x18
  4add10:	mov    r13,QWORD PTR [rsp+0x60]
  4add15:	mov    r12,QWORD PTR [rsp+0x68]
  4add1a:	jne    4add35 
  4add1c:	mov    r9b,0x1
  4add1f:	mov    ecx,0x1
  4add24:	mov    QWORD PTR [rsp+0x80],rcx
  4add2c:	mov    QWORD PTR [rsp+0x8],0x0
  4add35:	cmp    ebp,DWORD PTR [r15+0x218]
  4add3c:	jb     4addb1 
  4add3e:	mov    r14,QWORD PTR [rsp+0x198]
  4add46:	cmp    r14,rbx
  4add49:	jae    4ae2d9 
  4add4f:	mov    rcx,QWORD PTR [rsp+0x188]
  4add57:	mov    r13,QWORD PTR [rcx+0x8]
  4add5b:	mov    rcx,QWORD PTR [rax+r14*8]
  4add5f:	lea    r12,[rcx+0x1]
  4add63:	mov    QWORD PTR [rax+r14*8],r12
  4add67:	cmp    rcx,0x17
  4add6b:	ja     4ae2c4 
  4add71:	sub    r13d,DWORD PTR [rsp+0x10]
  4add76:	add    r13d,edi
  4add79:	mov    r14,QWORD PTR [rsp+0x168]
  4add81:	mov    DWORD PTR [r14+rcx*8],ebp
  4add85:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4add8b:	cmp    r12,0x18
  4add8f:	mov    r13,QWORD PTR [rsp+0x60]
  4add94:	mov    r12,QWORD PTR [rsp+0x68]
  4add99:	jne    4addb1 
  4add9b:	mov    r9b,0x1
  4add9e:	mov    ecx,0x1
  4adda3:	mov    QWORD PTR [rsp+0x78],rcx
  4adda8:	mov    QWORD PTR [rsp+0x10],0x0
  4addb1:	cmp    r8d,DWORD PTR [r15+0x218]
  4addb8:	jb     4adb60 
  4addbe:	mov    r14,QWORD PTR [rsp+0x180]
  4addc6:	cmp    r14,rbx
  4addc9:	jae    4ae2d9 
  4addcf:	mov    rcx,QWORD PTR [rsp+0x170]
  4addd7:	mov    r13,QWORD PTR [rcx+0x8]
  4adddb:	mov    rcx,QWORD PTR [rax+r14*8]
  4adddf:	lea    r12,[rcx+0x1]
  4adde3:	mov    QWORD PTR [rax+r14*8],r12
  4adde7:	cmp    rcx,0x17
  4addeb:	ja     4ae2c4 
  4addf1:	mov    rax,QWORD PTR [rsp+0x158]
  4addf9:	add    eax,edi
  4addfb:	add    r13d,eax
  4addfe:	mov    rax,QWORD PTR [rsp+0x160]
  4ade06:	mov    DWORD PTR [rax+rcx*8],r8d
  4ade0a:	mov    WORD PTR [rax+rcx*8+0x4],r13w
  4ade10:	cmp    r12,0x18
  4ade14:	mov    rax,QWORD PTR [rsp+0xa8]
  4ade1c:	mov    r13,QWORD PTR [rsp+0x60]
  4ade21:	mov    r12,QWORD PTR [rsp+0x68]
  4ade26:	jne    4adb60 
  4ade2c:	mov    r14,QWORD PTR [rsp+0x88]
  4ade34:	mov    QWORD PTR [rsp+0x18],r14
  4ade39:	mov    rdx,QWORD PTR [rsp+0x90]
  4ade41:	mov    QWORD PTR [rsp+0x20],rdx
  4ade46:	mov    rax,QWORD PTR [rsp+0x8]
  4ade4b:	mov    QWORD PTR [rsp+0x30],rax
  4ade50:	mov    r12,QWORD PTR [rsp+0x80]
  4ade58:	mov    QWORD PTR [rsp+0x28],r12
  4ade5d:	mov    rcx,QWORD PTR [rsp+0x10]
  4ade62:	mov    QWORD PTR [rsp+0x40],rcx
  4ade67:	mov    rsi,QWORD PTR [rsp+0x78]
  4ade6c:	mov    QWORD PTR [rsp+0x38],rsi
  4ade71:	mov    QWORD PTR [rsp+0x48],0x1
  4ade7a:	mov    QWORD PTR [rsp+0x50],0x0
  4ade83:	mov    eax,0x1
  4ade88:	mov    QWORD PTR [rsp+0x98],rax
  4ade90:	jmp    4adf84 
  4ade95:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4adea0:	xor    edi,edi
  4adea2:	mov    rcx,QWORD PTR [rsp+0x10]
  4adea7:	mov    esi,DWORD PTR [rsp+0x74]
  4adeab:	test   rdx,rdx
  4adeae:	jne    4adfd2 
  4adeb4:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4adec0:	test   r8,r8
  4adec3:	jne    4adff4 
  4adec9:	test   rcx,rcx
  4adecc:	jne    4ae019 
  4aded2:	mov    rdx,QWORD PTR [rsp+0x50]
  4aded7:	test   rdx,rdx
  4adeda:	jne    4ae048 
  4adee0:	jmp    4ad655 
  4adee5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4adef0:	mov    r14,QWORD PTR [rsp+0x88]
  4adef8:	mov    QWORD PTR [rsp+0x18],r14
  4adefd:	mov    rdx,QWORD PTR [rsp+0x90]
  4adf05:	mov    QWORD PTR [rsp+0x20],rdx
  4adf0a:	mov    rax,QWORD PTR [rsp+0x8]
  4adf0f:	mov    QWORD PTR [rsp+0x30],rax
  4adf14:	mov    r12,QWORD PTR [rsp+0x80]
  4adf1c:	mov    QWORD PTR [rsp+0x28],r12
  4adf21:	mov    rcx,QWORD PTR [rsp+0x10]
  4adf26:	mov    QWORD PTR [rsp+0x40],rcx
  4adf2b:	mov    rsi,QWORD PTR [rsp+0x78]
  4adf30:	mov    QWORD PTR [rsp+0x38],rsi
  4adf35:	mov    rdi,QWORD PTR [rsp+0x140]
  4adf3d:	jmp    4adf84 
  4adf3f:	mov    r14,QWORD PTR [rsp+0x88]
  4adf47:	mov    QWORD PTR [rsp+0x18],r14
  4adf4c:	mov    rdx,QWORD PTR [rsp+0x90]
  4adf54:	mov    QWORD PTR [rsp+0x20],rdx
  4adf59:	mov    rax,QWORD PTR [rsp+0x8]
  4adf5e:	mov    QWORD PTR [rsp+0x30],rax
  4adf63:	mov    r12,QWORD PTR [rsp+0x80]
  4adf6b:	mov    QWORD PTR [rsp+0x28],r12
  4adf70:	mov    rcx,QWORD PTR [rsp+0x10]
  4adf75:	mov    QWORD PTR [rsp+0x40],rcx
  4adf7a:	mov    rsi,QWORD PTR [rsp+0x78]
  4adf7f:	mov    QWORD PTR [rsp+0x38],rsi
  4adf84:	mov    DWORD PTR [rsp+0xc8],r10d
  4adf8c:	mov    DWORD PTR [rsp+0xd8],r11d
  4adf94:	mov    DWORD PTR [rsp+0xe8],ebp
  4adf9b:	mov    DWORD PTR [rsp+0xf8],r8d
  4adfa3:	mov    QWORD PTR [rsp+0x60],rsi
  4adfa8:	mov    esi,DWORD PTR [rsp+0x74]
  4adfac:	mov    r13,QWORD PTR [rsp+0x130]
  4adfb4:	mov    r11,QWORD PTR [rsp+0x150]
  4adfbc:	mov    rbp,QWORD PTR [rsp+0x148]
  4adfc4:	mov    r8,QWORD PTR [rsp+0x8]
  4adfc9:	test   rdx,rdx
  4adfcc:	je     4adec0 
  4adfd2:	mov    rax,rdx
  4adfd5:	sub    rax,rdi
  4adfd8:	jb     4ae28f 
  4adfde:	add    r14,rdi
  4adfe1:	mov    QWORD PTR [rsp+0x18],r14
  4adfe6:	mov    QWORD PTR [rsp+0x20],rax
  4adfeb:	test   r8,r8
  4adfee:	je     4adec9 
  4adff4:	mov    rax,r8
  4adff7:	mov    rdx,r8
  4adffa:	sub    rax,rdi
  4adffd:	jb     4ae28f 
  4ae003:	add    r12,rdi
  4ae006:	mov    QWORD PTR [rsp+0x28],r12
  4ae00b:	mov    QWORD PTR [rsp+0x30],rax
  4ae010:	test   rcx,rcx
  4ae013:	je     4aded2 
  4ae019:	mov    rax,rcx
  4ae01c:	mov    rdx,rcx
  4ae01f:	sub    rax,rdi
  4ae022:	jb     4ae28f 
  4ae028:	mov    rcx,QWORD PTR [rsp+0x60]
  4ae02d:	add    rcx,rdi
  4ae030:	mov    QWORD PTR [rsp+0x38],rcx
  4ae035:	mov    QWORD PTR [rsp+0x40],rax
  4ae03a:	mov    rdx,QWORD PTR [rsp+0x50]
  4ae03f:	test   rdx,rdx
  4ae042:	je     4ad655 
  4ae048:	mov    rax,rdx
  4ae04b:	sub    rax,rdi
  4ae04e:	jb     4ae28f 
  4ae054:	mov    r14,QWORD PTR [rsp+0x98]
  4ae05c:	add    r14,rdi
  4ae05f:	mov    QWORD PTR [rsp+0x48],r14
  4ae064:	mov    QWORD PTR [rsp+0x50],rax
  4ae069:	jmp    4ad655 
  4ae06e:	movups xmm0,XMMWORD PTR [rsp+0xc0]
  4ae076:	movups xmm1,XMMWORD PTR [rsp+0xd0]
  4ae07e:	movups xmm2,XMMWORD PTR [rsp+0xe0]
  4ae086:	movups xmm3,XMMWORD PTR [rsp+0xf0]
  4ae08e:	movups XMMWORD PTR [rsp+0x230],xmm3
  4ae096:	movups XMMWORD PTR [rsp+0x220],xmm2
  4ae09e:	movups XMMWORD PTR [rsp+0x210],xmm1
  4ae0a6:	movups XMMWORD PTR [rsp+0x200],xmm0
  4ae0ae:	mov    QWORD PTR [rsp+0x240],0x0
  4ae0ba:	xor    r12d,r12d
  4ae0bd:	jmp    4ae0cd 
  4ae0bf:	nop
  4ae0c0:	inc    r12
  4ae0c3:	cmp    r12,0x4
  4ae0c7:	je     4ae27d 
  4ae0cd:	mov    rax,r12
  4ae0d0:	shl    rax,0x4
  4ae0d4:	lea    rdx,[rsp+0x200]
  4ae0dc:	mov    rcx,QWORD PTR [rdx+rax*1]
  4ae0e0:	mov    edx,DWORD PTR [rdx+rax*1+0x8]
  4ae0e4:	mov    QWORD PTR [rsp+0xb8],r12
  4ae0ec:	mov    r8,QWORD PTR [rsp+rax*1+0x20]
  4ae0f1:	cmp    r8,0x40
  4ae0f5:	jb     4ae1b0 
  4ae0fb:	mov    rsi,QWORD PTR [r15+0x2b0]
  4ae102:	add    rsi,QWORD PTR [r15+0x270]
  4ae109:	mov    rdi,r8
  4ae10c:	shr    rdi,0x2
  4ae110:	cmp    rsi,rdi
  4ae113:	ja     4ae1b9 
  4ae119:	cmp    QWORD PTR [r15+0x298],0x0
  4ae121:	jne    4ae1b9 
  4ae127:	mov    rdi,QWORD PTR [rsp+r12*8+0x100]
  4ae12f:	mov    QWORD PTR [rsp+0x1c8],rdi
  4ae137:	cmp    rdi,rbx
  4ae13a:	jae    4ae2f3 
  4ae140:	shl    rdi,0x4
  4ae144:	mov    rax,QWORD PTR [rsp+0xa0]
  4ae14c:	mov    rsi,QWORD PTR [rax+rdi*1]
  4ae150:	mov    rdx,QWORD PTR [rax+rdi*1+0x8]
  4ae155:	mov    rcx,rdx
  4ae158:	sub    rcx,r8
  4ae15b:	lea    rax,[rsp+0x120]
  4ae163:	mov    QWORD PTR [rsp+0x1d0],rax
  4ae16b:	lea    rax,[rsp+0xb8]
  4ae173:	mov    QWORD PTR [rsp+0x1d8],rax
  4ae17b:	lea    rax,[rsp+0x1c8]
  4ae183:	mov    QWORD PTR [rsp+0x1e0],rax
  4ae18b:	mov    QWORD PTR [rsp+0x1e8],r15
  4ae193:	mov    rdi,r15
  4ae196:	lea    r8,[rsp+0x1d0]
  4ae19e:	lea    r9,[rip+0x1e934b]        # 6974f0 
  4ae1a5:	call   60fe50 
  4ae1aa:	jmp    4ae0c0 
  4ae1af:	nop
  4ae1b0:	test   r8,r8
  4ae1b3:	je     4ae0c0 
  4ae1b9:	add    rax,rsp
  4ae1bc:	add    rax,0x18
  4ae1c0:	mov    rsi,QWORD PTR [rax]
  4ae1c3:	mov    r9d,0x1
  4ae1c9:	nop    DWORD PTR [rax+0x0]
  4ae1d0:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4ae1d6:	movzx  eax,WORD PTR [rcx+rax*2]
  4ae1da:	add    rax,QWORD PTR [rcx+0x208]
  4ae1e1:	mov    edx,edx
  4ae1e3:	mov    edx,DWORD PTR [rax+rdx*4]
  4ae1e6:	cmp    edx,DWORD PTR [r15+0x218]
  4ae1ed:	jb     4ae26c 
  4ae1ef:	mov    rax,QWORD PTR [rsp+0xb8]
  4ae1f7:	mov    rdi,QWORD PTR [rsp+rax*8+0x100]
  4ae1ff:	cmp    rdi,rbx
  4ae202:	jae    4ae2b4 
  4ae208:	mov    r10,rdi
  4ae20b:	shl    r10,0x4
  4ae20f:	mov    r11,QWORD PTR [rsp+0xa0]
  4ae217:	mov    r10,QWORD PTR [r11+r10*1+0x8]
  4ae21c:	shl    rax,0x4
  4ae220:	mov    rbp,QWORD PTR [rsp+rax*1+0x20]
  4ae225:	mov    r14,QWORD PTR [rsp+0x120]
  4ae22d:	mov    r11,QWORD PTR [rsp+0x128]
  4ae235:	mov    rax,QWORD PTR [r14+rdi*8]
  4ae239:	lea    r13,[rax+0x1]
  4ae23d:	mov    QWORD PTR [r14+rdi*8],r13
  4ae241:	cmp    rax,0x18
  4ae245:	jae    4ae29f 
  4ae247:	sub    r10d,ebp
  4ae24a:	add    r10d,r9d
  4ae24d:	lea    rdi,[rdi+rdi*2]
  4ae251:	shl    rdi,0x6
  4ae255:	add    r11,rdi
  4ae258:	mov    DWORD PTR [r11+rax*8],edx
  4ae25c:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4ae262:	cmp    r13,0x18
  4ae266:	je     4ae0c0 
  4ae26c:	cmp    r8,r9
  4ae26f:	je     4ae0c0 
  4ae275:	inc    r9
  4ae278:	jmp    4ae1d0 
  4ae27d:	add    rsp,0x248
  4ae284:	pop    rbx
  4ae285:	pop    r12
  4ae287:	pop    r13
  4ae289:	pop    r14
  4ae28b:	pop    r15
  4ae28d:	pop    rbp
  4ae28e:	ret
  4ae28f:	lea    rcx,[rip+0x1e91b2]        # 697448 
  4ae296:	mov    rsi,rdx
  4ae299:	call   QWORD PTR [rip+0x1f24c9]        # 6a0768 
  4ae29f:	lea    rdx,[rip+0x1eb562]        # 699808 
  4ae2a6:	mov    esi,0x18
  4ae2ab:	mov    rdi,rax
  4ae2ae:	call   QWORD PTR [rip+0x1f247c]        # 6a0730 
  4ae2b4:	lea    rdx,[rip+0x1eb4bd]        # 699778 
  4ae2bb:	mov    rsi,rbx
  4ae2be:	call   QWORD PTR [rip+0x1f246c]        # 6a0730 
  4ae2c4:	lea    rdx,[rip+0x1eb53d]        # 699808 
  4ae2cb:	mov    esi,0x18
  4ae2d0:	mov    rdi,rcx
  4ae2d3:	call   QWORD PTR [rip+0x1f2457]        # 6a0730 
  4ae2d9:	mov    QWORD PTR [rsp+0x58],r14
  4ae2de:	lea    rdx,[rip+0x1eb493]        # 699778 
  4ae2e5:	mov    rdi,QWORD PTR [rsp+0x58]
  4ae2ea:	mov    rsi,rbx
  4ae2ed:	call   QWORD PTR [rip+0x1f243d]        # 6a0730 
  4ae2f3:	lea    rdx,[rip+0x1e9166]        # 697460 
  4ae2fa:	mov    rsi,rbx
  4ae2fd:	call   QWORD PTR [rip+0x1f242d]        # 6a0730 
  4ae303:	lea    r8,[rip+0x1ee5ee]        # 69c8f8 
  4ae30a:	mov    rsi,rcx
  4ae30d:	mov    rdx,rax
  4ae310:	call   QWORD PTR [rip+0x1f25b2]        # 6a08c8 
  4ae316:	lea    r8,[rip+0x1ee5f3]        # 69c910 
  4ae31d:	mov    rsi,rcx
  4ae320:	call   QWORD PTR [rip+0x1f25a2]        # 6a08c8 
