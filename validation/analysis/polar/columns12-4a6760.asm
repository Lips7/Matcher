
/workspace/scratch/batchlab/profile-on-columns12:     file format elf64-x86-64


Disassembly of section .text:

00000000004a6760 :
  4a6760:	push   rbp
  4a6761:	push   r15
  4a6763:	push   r14
  4a6765:	push   r13
  4a6767:	push   r12
  4a6769:	push   rbx
  4a676a:	sub    rsp,0x168
  4a6771:	mov    QWORD PTR [rsp+0x8],r9
  4a6776:	mov    QWORD PTR [rsp+0x18],r8
  4a677b:	mov    DWORD PTR [rsp+0xbc],esi
  4a6782:	mov    QWORD PTR [rsp+0xc0],rdi
  4a678a:	mov    DWORD PTR [rsp+0xc8],0x0
  4a6795:	mov    QWORD PTR [rsp+0xd0],rdi
  4a679d:	mov    DWORD PTR [rsp+0xd8],0x0
  4a67a8:	mov    QWORD PTR [rsp+0xe0],rdi
  4a67b0:	mov    DWORD PTR [rsp+0xe8],0x0
  4a67bb:	mov    QWORD PTR [rsp+0x88],rdi
  4a67c3:	mov    QWORD PTR [rsp+0xf0],rdi
  4a67cb:	mov    DWORD PTR [rsp+0xf8],0x0
  4a67d6:	pxor   xmm0,xmm0
  4a67da:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4a67e3:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4a67ec:	mov    QWORD PTR [rsp+0x40],0x1
  4a67f5:	mov    QWORD PTR [rsp+0x48],0x0
  4a67fe:	mov    QWORD PTR [rsp+0x50],0x1
  4a6807:	mov    QWORD PTR [rsp+0x58],0x0
  4a6810:	mov    QWORD PTR [rsp+0x60],0x1
  4a6819:	mov    QWORD PTR [rsp+0x68],0x0
  4a6822:	mov    QWORD PTR [rsp+0x70],0x1
  4a682b:	mov    QWORD PTR [rsp+0x78],0x0
  4a6834:	mov    QWORD PTR [rsp+0x10],rcx
  4a6839:	shl    rcx,0x4
  4a683d:	mov    QWORD PTR [rsp+0xa8],rdx
  4a6845:	add    rcx,rdx
  4a6848:	mov    QWORD PTR [rsp+0x128],rcx
  4a6850:	mov    QWORD PTR [rsp+0xa0],0x0
  4a685c:	test   BYTE PTR [rsp+0xbc],0x1
  4a6864:	je     4a6ab0 
  4a686a:	mov    eax,0x4
  4a686f:	xor    esi,esi
  4a6871:	mov    rbx,QWORD PTR [rsp+0x128]
  4a6879:	movabs r14,0x8080808080808080
  4a6883:	mov    r15,QWORD PTR [rsp+0xa8]
  4a688b:	mov    r13,QWORD PTR [rsp+0xa0]
  4a6893:	lea    r8,[rsi*8+0x4]
  4a689b:	inc    rsi
  4a689e:	neg    rax
  4a68a1:	mov    r12,QWORD PTR [rsp+0x88]
  4a68a9:	nop    DWORD PTR [rax+0x0]
  4a68b0:	cmp    QWORD PTR [rsp+r8*2+0x40],0x0
  4a68b6:	je     4a68e3 
  4a68b8:	add    r8,0x8
  4a68bc:	lea    rcx,[rax+rsi*1]
  4a68c0:	inc    rcx
  4a68c3:	inc    rsi
  4a68c6:	cmp    rcx,0x1
  4a68ca:	jne    4a68b0 
  4a68cc:	jmp    4a6ba0 
  4a68d1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a68e0:	inc    r13
  4a68e3:	cmp    r15,rbx
  4a68e6:	je     4a7305 
  4a68ec:	mov    rax,r15
  4a68ef:	add    r15,0x10
  4a68f3:	mov    rcx,QWORD PTR [rax+0x8]
  4a68f7:	test   rcx,rcx
  4a68fa:	je     4a68e0 
  4a68fc:	mov    rdi,QWORD PTR [rax]
  4a68ff:	cmp    BYTE PTR [rdi],0x0
  4a6902:	js     4a6aab 
  4a6908:	mov    rdx,rcx
  4a690b:	and    rdx,0xffffffffffffffc0
  4a690f:	lea    r9,[rdi+rdx*1]
  4a6913:	test   rdx,rdx
  4a6916:	je     4a6962 
  4a6918:	xor    eax,eax
  4a691a:	nop    WORD PTR [rax+rax*1+0x0]
  4a6920:	lea    r10,[rdi+rax*1]
  4a6924:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4a6929:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4a692f:	por    xmm1,xmm0
  4a6933:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4a6939:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4a693f:	por    xmm2,xmm0
  4a6943:	por    xmm2,xmm1
  4a6947:	pmovmskb r11d,xmm2
  4a694c:	test   r11d,r11d
  4a694f:	jne    4a6a50 
  4a6955:	add    rax,0x40
  4a6959:	add    r10,0x40
  4a695d:	cmp    r10,r9
  4a6960:	jne    4a6920 
  4a6962:	mov    rax,rcx
  4a6965:	movabs r10,0x7fffffffffffffc0
  4a696f:	and    rax,r10
  4a6972:	add    rax,rdi
  4a6975:	mov    r10,rcx
  4a6978:	and    r10,0x38
  4a697c:	je     4a69a3 
  4a697e:	xor    r11d,r11d
  4a6981:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a6990:	test   QWORD PTR [rax+r11*1],r14
  4a6994:	jne    4a6a27 
  4a699a:	add    r11,0x8
  4a699e:	cmp    r10,r11
  4a69a1:	jne    4a6990 
  4a69a3:	mov    r11d,ecx
  4a69a6:	and    r11d,0x7
  4a69aa:	je     4a68e0 
  4a69b0:	cmp    BYTE PTR [rax+r10*1],0x0
  4a69b5:	js     4a6a27 
  4a69b7:	cmp    r11d,0x1
  4a69bb:	je     4a68e0 
  4a69c1:	cmp    BYTE PTR [rax+r10*1+0x1],0x0
  4a69c7:	js     4a6a27 
  4a69c9:	cmp    r11d,0x2
  4a69cd:	je     4a68e0 
  4a69d3:	cmp    BYTE PTR [rax+r10*1+0x2],0x0
  4a69d9:	js     4a6a27 
  4a69db:	cmp    r11d,0x3
  4a69df:	je     4a68e0 
  4a69e5:	cmp    BYTE PTR [rax+r10*1+0x3],0x0
  4a69eb:	js     4a6a27 
  4a69ed:	cmp    r11d,0x4
  4a69f1:	je     4a68e0 
  4a69f7:	cmp    BYTE PTR [rax+r10*1+0x4],0x0
  4a69fd:	js     4a6a27 
  4a69ff:	cmp    r11d,0x5
  4a6a03:	je     4a68e0 
  4a6a09:	cmp    BYTE PTR [rax+r10*1+0x5],0x0
  4a6a0f:	js     4a6a27 
  4a6a11:	cmp    r11d,0x6
  4a6a15:	je     4a68e0 
  4a6a1b:	cmp    BYTE PTR [rax+r10*1+0x6],0x0
  4a6a21:	jns    4a68e0 
  4a6a27:	test   rdx,rdx
  4a6a2a:	je     4a6a3b 
  4a6a2c:	cmp    rdx,rcx
  4a6a2f:	je     4a6a3b 
  4a6a31:	cmp    BYTE PTR [r9],0xc0
  4a6a35:	jl     4a7656 
  4a6a3b:	and    ecx,0x3f
  4a6a3e:	mov    r10,r9
  4a6a41:	jmp    4a6a6e 
  4a6a43:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a6a50:	test   rax,rax
  4a6a53:	je     4a6a6b 
  4a6a55:	cmp    rcx,rax
  4a6a58:	jbe    4a6a65 
  4a6a5a:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4a6a5e:	jge    4a6a6b 
  4a6a60:	jmp    4a760f 
  4a6a65:	jne    4a760f 
  4a6a6b:	sub    rcx,rax
  4a6a6e:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4a6a7a:	mov    QWORD PTR [rsp+rsi*8+0xf8],r13
  4a6a82:	inc    r13
  4a6a85:	mov    QWORD PTR [rsp+r8*2+0x38],r10
  4a6a8a:	mov    QWORD PTR [rsp+r8*2+0x40],rcx
  4a6a8f:	cmp    rsi,0x5
  4a6a93:	mov    eax,0x4
  4a6a98:	cmovae rax,rsi
  4a6a9c:	cmp    rsi,0x3
  4a6aa0:	jbe    4a6893 
  4a6aa6:	jmp    4a6ba0 
  4a6aab:	mov    r10,rdi
  4a6aae:	jmp    4a6a6e 
  4a6ab0:	mov    edx,0x4
  4a6ab5:	xor    eax,eax
  4a6ab7:	mov    r9,QWORD PTR [rsp+0x128]
  4a6abf:	mov    r15,QWORD PTR [rsp+0xa8]
  4a6ac7:	mov    r13,QWORD PTR [rsp+0xa0]
  4a6acf:	mov    r12,QWORD PTR [rsp+0x88]
  4a6ad7:	lea    rcx,[rax*8+0x4]
  4a6adf:	inc    rax
  4a6ae2:	neg    rdx
  4a6ae5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a6af0:	cmp    QWORD PTR [rsp+rcx*2+0x40],0x0
  4a6af6:	je     4a6b20 
  4a6af8:	add    rcx,0x8
  4a6afc:	lea    rsi,[rdx+rax*1]
  4a6b00:	inc    rsi
  4a6b03:	inc    rax
  4a6b06:	cmp    rsi,0x1
  4a6b0a:	jne    4a6af0 
  4a6b0c:	jmp    4a6ba0 
  4a6b11:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a6b20:	cmp    r15,r9
  4a6b23:	je     4a7305 
  4a6b29:	mov    rsi,r13
  4a6b2c:	mov    rdi,r15
  4a6b2f:	nop
  4a6b30:	mov    rdx,QWORD PTR [rdi+0x8]
  4a6b34:	test   rdx,rdx
  4a6b37:	jne    4a6b50 
  4a6b39:	add    rdi,0x10
  4a6b3d:	inc    rsi
  4a6b40:	cmp    rdi,r9
  4a6b43:	jne    4a6b30 
  4a6b45:	jmp    4a7305 
  4a6b4a:	nop    WORD PTR [rax+rax*1+0x0]
  4a6b50:	mov    r8,QWORD PTR [rdi]
  4a6b53:	lea    r13,[rsi+0x1]
  4a6b57:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4a6b62:	mov    QWORD PTR [rsp+rax*8+0xf8],rsi
  4a6b6a:	mov    QWORD PTR [rsp+rcx*2+0x38],r8
  4a6b6f:	mov    QWORD PTR [rsp+rcx*2+0x40],rdx
  4a6b74:	cmp    rax,0x5
  4a6b78:	mov    edx,0x4
  4a6b7d:	cmovae rdx,rax
  4a6b81:	lea    r15,[rdi+0x10]
  4a6b85:	cmp    rax,0x3
  4a6b89:	jbe    4a6ad7 
  4a6b8f:	inc    rsi
  4a6b92:	add    rdi,0x10
  4a6b96:	mov    r13,rsi
  4a6b99:	mov    r15,rdi
  4a6b9c:	nop    DWORD PTR [rax+0x0]
  4a6ba0:	mov    QWORD PTR [rsp+0xa0],r13
  4a6ba8:	mov    QWORD PTR [rsp+0xa8],r15
  4a6bb0:	mov    rbp,QWORD PTR [rsp+0x40]
  4a6bb5:	mov    rcx,QWORD PTR [rsp+0x48]
  4a6bba:	mov    r13,QWORD PTR [rsp+0x50]
  4a6bbf:	mov    r14,QWORD PTR [rsp+0x58]
  4a6bc4:	mov    rbx,QWORD PTR [rsp+0x60]
  4a6bc9:	mov    r10,QWORD PTR [rsp+0x68]
  4a6bce:	mov    rax,QWORD PTR [rsp+0x70]
  4a6bd3:	mov    QWORD PTR [rsp+0x130],rax
  4a6bdb:	cmp    rcx,r14
  4a6bde:	mov    rax,r14
  4a6be1:	cmovb  rax,rcx
  4a6be5:	mov    r11,QWORD PTR [rsp+0x78]
  4a6bea:	cmp    rax,r10
  4a6bed:	cmovae rax,r10
  4a6bf1:	cmp    rax,r11
  4a6bf4:	cmovae rax,r11
  4a6bf8:	cmp    rax,0x100
  4a6bfe:	mov    r15d,0x100
  4a6c04:	cmovb  r15,rax
  4a6c08:	test   rax,rax
  4a6c0b:	je     4a6e60 
  4a6c11:	mov    QWORD PTR [rsp+0x80],r11
  4a6c19:	mov    QWORD PTR [rsp+0x30],r10
  4a6c1e:	mov    r12,QWORD PTR [rsp+0x88]
  4a6c26:	mov    rax,QWORD PTR [r12+0x208]
  4a6c2e:	mov    r11d,DWORD PTR [r12+0x218]
  4a6c36:	mov    edx,DWORD PTR [rsp+0xc8]
  4a6c3d:	mov    esi,DWORD PTR [rsp+0xd8]
  4a6c44:	mov    edi,DWORD PTR [rsp+0xe8]
  4a6c4b:	mov    r9d,DWORD PTR [rsp+0xf8]
  4a6c53:	mov    r10,QWORD PTR [rsp+0x100]
  4a6c5b:	mov    QWORD PTR [rsp],r10
  4a6c5f:	mov    r8,r13
  4a6c62:	mov    r13,QWORD PTR [rsp+0x108]
  4a6c6a:	mov    r10,QWORD PTR [rsp+0x110]
  4a6c72:	mov    QWORD PTR [rsp+0x120],r10
  4a6c7a:	mov    QWORD PTR [rsp+0x160],r15
  4a6c82:	mov    r10,r15
  4a6c85:	neg    r10
  4a6c88:	mov    r15d,0x1
  4a6c8e:	mov    QWORD PTR [rsp+0x98],r8
  4a6c96:	mov    QWORD PTR [rsp+0x90],r8
  4a6c9e:	mov    QWORD PTR [rsp+0x38],rbp
  4a6ca3:	mov    QWORD PTR [rsp+0x28],r14
  4a6ca8:	mov    QWORD PTR [rsp+0x140],r14
  4a6cb0:	mov    QWORD PTR [rsp+0x20],rcx
  4a6cb5:	mov    QWORD PTR [rsp+0xb0],rcx
  4a6cbd:	mov    QWORD PTR [rsp+0x138],r13
  4a6cc5:	mov    r14,rbp
  4a6cc8:	mov    rbp,QWORD PTR [rsp+0x130]
  4a6cd0:	jmp    4a6cf4 
  4a6cd2:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a6ce0:	lea    rcx,[r10+r15*1]
  4a6ce4:	inc    rcx
  4a6ce7:	inc    r15
  4a6cea:	cmp    rcx,0x1
  4a6cee:	je     4a6e73 
  4a6cf4:	movzx  ecx,BYTE PTR [r14+r15*1-0x1]
  4a6cfa:	movzx  ecx,WORD PTR [r12+rcx*2]
  4a6cff:	mov    edx,edx
  4a6d01:	add    rcx,rax
  4a6d04:	mov    edx,DWORD PTR [rcx+rdx*4]
  4a6d07:	mov    rcx,QWORD PTR [rsp+0x98]
  4a6d0f:	movzx  ecx,BYTE PTR [rcx+r15*1-0x1]
  4a6d15:	movzx  ecx,WORD PTR [r12+rcx*2]
  4a6d1a:	mov    esi,esi
  4a6d1c:	add    rcx,rax
  4a6d1f:	mov    esi,DWORD PTR [rcx+rsi*4]
  4a6d22:	movzx  ecx,BYTE PTR [rbx+r15*1-0x1]
  4a6d28:	movzx  ecx,WORD PTR [r12+rcx*2]
  4a6d2d:	mov    edi,edi
  4a6d2f:	add    rcx,rax
  4a6d32:	mov    edi,DWORD PTR [rcx+rdi*4]
  4a6d35:	movzx  ecx,BYTE PTR [rbp+r15*1-0x1]
  4a6d3b:	movzx  ecx,WORD PTR [r12+rcx*2]
  4a6d40:	mov    r8d,r9d
  4a6d43:	add    rcx,rax
  4a6d46:	mov    r9d,DWORD PTR [rcx+r8*4]
  4a6d4a:	cmp    edx,r11d
  4a6d4d:	setae  cl
  4a6d50:	jae    4a6d65 
  4a6d52:	cmp    esi,r11d
  4a6d55:	jae    4a6d65 
  4a6d57:	cmp    edi,r11d
  4a6d5a:	jae    4a6d65 
  4a6d5c:	cmp    r9d,r11d
  4a6d5f:	jb     4a6ce0 
  4a6d65:	cmp    edx,r11d
  4a6d68:	jb     4a6dce 
  4a6d6a:	mov    r13,rbx
  4a6d6d:	mov    rbx,rbp
  4a6d70:	mov    rbp,QWORD PTR [rsp]
  4a6d74:	cmp    rbp,QWORD PTR [rsp+0x10]
  4a6d79:	jae    4a756d 
  4a6d7f:	cmp    rbp,QWORD PTR [rsp+0x8]
  4a6d84:	jae    4a75a1 
  4a6d8a:	mov    r8,r10
  4a6d8d:	mov    r10,r14
  4a6d90:	mov    r14,QWORD PTR [rsp+0x18]
  4a6d95:	mov    BYTE PTR [r14+rbp*1],0x1
  4a6d9a:	mov    r14d,0x1
  4a6da0:	mov    QWORD PTR [rsp+0x38],r14
  4a6da5:	mov    QWORD PTR [rsp+0x20],0x0
  4a6dae:	mov    QWORD PTR [rsp+0xb0],0x0
  4a6dba:	mov    rbp,rbx
  4a6dbd:	mov    rbx,r13
  4a6dc0:	mov    r13,QWORD PTR [rsp+0x138]
  4a6dc8:	mov    r14,r10
  4a6dcb:	mov    r10,r8
  4a6dce:	cmp    esi,r11d
  4a6dd1:	jb     4a6e18 
  4a6dd3:	cmp    r13,QWORD PTR [rsp+0x10]
  4a6dd8:	jae    4a7583 
  4a6dde:	cmp    r13,QWORD PTR [rsp+0x8]
  4a6de3:	jae    4a759d 
  4a6de9:	mov    rcx,QWORD PTR [rsp+0x18]
  4a6dee:	mov    BYTE PTR [rcx+r13*1],0x1
  4a6df3:	mov    cl,0x1
  4a6df5:	mov    r8d,0x1
  4a6dfb:	mov    QWORD PTR [rsp+0x90],r8
  4a6e03:	mov    QWORD PTR [rsp+0x28],0x0
  4a6e0c:	mov    QWORD PTR [rsp+0x140],0x0
  4a6e18:	cmp    edi,r11d
  4a6e1b:	jae    4a6eb0 
  4a6e21:	cmp    r9d,r11d
  4a6e24:	jae    4a6f2f 
  4a6e2a:	test   cl,cl
  4a6e2c:	je     4a6ce0 
  4a6e32:	mov    r13,QWORD PTR [rsp+0x90]
  4a6e3a:	mov    r10,QWORD PTR [rsp+0x30]
  4a6e3f:	mov    r14,QWORD PTR [rsp+0x28]
  4a6e44:	mov    r8,QWORD PTR [rsp+0x38]
  4a6e49:	mov    rcx,QWORD PTR [rsp+0x20]
  4a6e4e:	jmp    4a6f11 
  4a6e53:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a6e60:	mov    r8,rbp
  4a6e63:	xor    r15d,r15d
  4a6e66:	mov    rbp,QWORD PTR [rsp+0x130]
  4a6e6e:	jmp    4a7168 
  4a6e73:	mov    rax,QWORD PTR [rsp+0x90]
  4a6e7b:	mov    r8,QWORD PTR [rsp+0x38]
  4a6e80:	mov    QWORD PTR [rsp+0x40],r8
  4a6e85:	mov    rcx,QWORD PTR [rsp+0x20]
  4a6e8a:	mov    QWORD PTR [rsp+0x48],rcx
  4a6e8f:	mov    r13,rax
  4a6e92:	mov    QWORD PTR [rsp+0x50],rax
  4a6e97:	mov    r14,QWORD PTR [rsp+0x28]
  4a6e9c:	mov    QWORD PTR [rsp+0x58],r14
  4a6ea1:	mov    r15,QWORD PTR [rsp+0x160]
  4a6ea9:	mov    r10,QWORD PTR [rsp+0x30]
  4a6eae:	jmp    4a6f25 
  4a6eb0:	mov    r13,QWORD PTR [rsp+0x90]
  4a6eb8:	mov    r10,QWORD PTR [rsp+0x120]
  4a6ec0:	cmp    r10,QWORD PTR [rsp+0x10]
  4a6ec5:	jae    4a7622 
  4a6ecb:	cmp    r10,QWORD PTR [rsp+0x8]
  4a6ed0:	mov    r14,QWORD PTR [rsp+0x28]
  4a6ed5:	mov    r8,QWORD PTR [rsp+0x38]
  4a6eda:	mov    rcx,QWORD PTR [rsp+0x20]
  4a6edf:	jae    4a763c 
  4a6ee5:	mov    rax,QWORD PTR [rsp+0x18]
  4a6eea:	mov    BYTE PTR [rax+r10*1],0x1
  4a6eef:	mov    QWORD PTR [rsp+0x60],0x1
  4a6ef8:	mov    QWORD PTR [rsp+0x68],0x0
  4a6f01:	mov    ebx,0x1
  4a6f06:	mov    r10d,0x0
  4a6f0c:	cmp    r9d,r11d
  4a6f0f:	jae    4a6f4b 
  4a6f11:	mov    QWORD PTR [rsp+0x40],r8
  4a6f16:	mov    QWORD PTR [rsp+0x48],rcx
  4a6f1b:	mov    QWORD PTR [rsp+0x50],r13
  4a6f20:	mov    QWORD PTR [rsp+0x58],r14
  4a6f25:	mov    r11,QWORD PTR [rsp+0x80]
  4a6f2d:	jmp    4a6faa 
  4a6f2f:	mov    r13,QWORD PTR [rsp+0x90]
  4a6f37:	mov    r10,QWORD PTR [rsp+0x30]
  4a6f3c:	mov    r14,QWORD PTR [rsp+0x28]
  4a6f41:	mov    r8,QWORD PTR [rsp+0x38]
  4a6f46:	mov    rcx,QWORD PTR [rsp+0x20]
  4a6f4b:	mov    QWORD PTR [rsp+0x40],r8
  4a6f50:	mov    QWORD PTR [rsp+0x48],rcx
  4a6f55:	mov    QWORD PTR [rsp+0x50],r13
  4a6f5a:	mov    QWORD PTR [rsp+0x58],r14
  4a6f5f:	mov    rax,QWORD PTR [rsp+0x118]
  4a6f67:	cmp    rax,QWORD PTR [rsp+0x10]
  4a6f6c:	jae    4a75db 
  4a6f72:	cmp    rax,QWORD PTR [rsp+0x8]
  4a6f77:	jae    4a75f5 
  4a6f7d:	mov    rcx,QWORD PTR [rsp+0x18]
  4a6f82:	mov    BYTE PTR [rcx+rax*1],0x1
  4a6f86:	mov    QWORD PTR [rsp+0x70],0x1
  4a6f8f:	mov    QWORD PTR [rsp+0x78],0x0
  4a6f98:	mov    ebp,0x1
  4a6f9d:	xor    r11d,r11d
  4a6fa0:	mov    r14,QWORD PTR [rsp+0x28]
  4a6fa5:	mov    rcx,QWORD PTR [rsp+0x20]
  4a6faa:	mov    DWORD PTR [rsp+0xc8],edx
  4a6fb1:	mov    DWORD PTR [rsp+0xd8],esi
  4a6fb8:	mov    DWORD PTR [rsp+0xe8],edi
  4a6fbf:	mov    DWORD PTR [rsp+0xf8],r9d
  4a6fc7:	cmp    r15,0x100
  4a6fce:	jne    4a7160 
  4a6fd4:	mov    QWORD PTR [rsp+0x20],rcx
  4a6fd9:	mov    rdx,QWORD PTR [r12+0x2b0]
  4a6fe1:	add    rdx,QWORD PTR [r12+0x270]
  4a6fe9:	mov    r15d,0x100
  4a6fef:	cmp    rdx,0x20
  4a6ff3:	mov    rcx,QWORD PTR [rsp+0xb0]
  4a6ffb:	ja     4a7168 
  4a7001:	shl    rdx,0x6
  4a7005:	cmp    rdx,0x201
  4a700c:	mov    eax,0x200
  4a7011:	cmovb  rdx,rax
  4a7015:	cmp    rcx,rdx
  4a7018:	mov    rax,QWORD PTR [rsp+0x140]
  4a7020:	mov    QWORD PTR [rsp+0x80],r11
  4a7028:	mov    QWORD PTR [rsp+0x98],rdx
  4a7030:	jb     4a70b0 
  4a7032:	mov    QWORD PTR [rsp+0x30],r10
  4a7037:	lea    rdi,[rsp+0x148]
  4a703f:	mov    rsi,r12
  4a7042:	mov    rdx,r8
  4a7045:	call   5d8a60 
  4a704a:	cmp    DWORD PTR [rsp+0x148],0x1
  4a7052:	jne    4a7077 
  4a7054:	mov    rdx,QWORD PTR [rsp]
  4a7058:	cmp    rdx,QWORD PTR [rsp+0x10]
  4a705d:	jae    4a769e 
  4a7063:	cmp    rdx,QWORD PTR [rsp+0x8]
  4a7068:	jae    4a75a1 
  4a706e:	mov    rax,QWORD PTR [rsp+0x18]
  4a7073:	mov    BYTE PTR [rax+rdx*1],0x1
  4a7077:	mov    QWORD PTR [rsp+0x40],0x1
  4a7080:	mov    QWORD PTR [rsp+0x48],0x0
  4a7089:	mov    r8d,0x1
  4a708f:	mov    QWORD PTR [rsp+0x20],0x0
  4a7098:	mov    rax,r14
  4a709b:	mov    r10,QWORD PTR [rsp+0x30]
  4a70a0:	mov    r11,QWORD PTR [rsp+0x80]
  4a70a8:	mov    rdx,QWORD PTR [rsp+0x98]
  4a70b0:	cmp    rax,rdx
  4a70b3:	jb     4a713b 
  4a70b9:	mov    QWORD PTR [rsp+0x38],r8
  4a70be:	lea    rdi,[rsp+0x148]
  4a70c6:	mov    rsi,r12
  4a70c9:	mov    rdx,r13
  4a70cc:	mov    rcx,rax
  4a70cf:	mov    r13,r10
  4a70d2:	call   5d8a60 
  4a70d7:	mov    r10,r13
  4a70da:	cmp    DWORD PTR [rsp+0x148],0x1
  4a70e2:	jne    4a710b 
  4a70e4:	mov    rcx,QWORD PTR [rsp+0x138]
  4a70ec:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a70f1:	jae    4a7680 
  4a70f7:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a70fc:	jae    4a7666 
  4a7102:	mov    rax,QWORD PTR [rsp+0x18]
  4a7107:	mov    BYTE PTR [rax+rcx*1],0x1
  4a710b:	mov    QWORD PTR [rsp+0x50],0x1
  4a7114:	mov    QWORD PTR [rsp+0x58],0x0
  4a711d:	mov    r13d,0x1
  4a7123:	xor    r14d,r14d
  4a7126:	mov    r11,QWORD PTR [rsp+0x80]
  4a712e:	mov    r8,QWORD PTR [rsp+0x38]
  4a7133:	mov    rdx,QWORD PTR [rsp+0x98]
  4a713b:	cmp    r10,rdx
  4a713e:	mov    QWORD PTR [rsp+0x28],r14
  4a7143:	jae    4a71f2 
  4a7149:	mov    rcx,QWORD PTR [rsp+0x20]
  4a714e:	cmp    r11,rdx
  4a7151:	jb     4a7168 
  4a7153:	jmp    4a727f 
  4a7158:	nop    DWORD PTR [rax+rax*1+0x0]
  4a7160:	mov    rcx,QWORD PTR [rsp+0xb0]
  4a7168:	test   rcx,rcx
  4a716b:	je     4a7186 
  4a716d:	mov    rax,rcx
  4a7170:	sub    rax,r15
  4a7173:	jb     4a7557 
  4a7179:	add    r8,r15
  4a717c:	mov    QWORD PTR [rsp+0x40],r8
  4a7181:	mov    QWORD PTR [rsp+0x48],rax
  4a7186:	test   r14,r14
  4a7189:	je     4a71a7 
  4a718b:	mov    rax,r14
  4a718e:	mov    rcx,r14
  4a7191:	sub    rax,r15
  4a7194:	jb     4a7557 
  4a719a:	add    r13,r15
  4a719d:	mov    QWORD PTR [rsp+0x50],r13
  4a71a2:	mov    QWORD PTR [rsp+0x58],rax
  4a71a7:	test   r10,r10
  4a71aa:	je     4a71c8 
  4a71ac:	mov    rax,r10
  4a71af:	mov    rcx,r10
  4a71b2:	sub    rax,r15
  4a71b5:	jb     4a7557 
  4a71bb:	add    rbx,r15
  4a71be:	mov    QWORD PTR [rsp+0x60],rbx
  4a71c3:	mov    QWORD PTR [rsp+0x68],rax
  4a71c8:	test   r11,r11
  4a71cb:	je     4a685c 
  4a71d1:	mov    rax,r11
  4a71d4:	mov    rcx,r11
  4a71d7:	sub    rax,r15
  4a71da:	jb     4a7557 
  4a71e0:	add    rbp,r15
  4a71e3:	mov    QWORD PTR [rsp+0x70],rbp
  4a71e8:	mov    QWORD PTR [rsp+0x78],rax
  4a71ed:	jmp    4a685c 
  4a71f2:	mov    r12,rdx
  4a71f5:	lea    rdi,[rsp+0x148]
  4a71fd:	mov    rsi,QWORD PTR [rsp+0x88]
  4a7205:	mov    rdx,rbx
  4a7208:	mov    rcx,r10
  4a720b:	mov    rbx,r8
  4a720e:	call   5d8a60 
  4a7213:	mov    r8,rbx
  4a7216:	mov    r11,QWORD PTR [rsp+0x80]
  4a721e:	cmp    DWORD PTR [rsp+0x148],0x1
  4a7226:	jne    4a724f 
  4a7228:	mov    rcx,QWORD PTR [rsp+0x120]
  4a7230:	cmp    rcx,QWORD PTR [rsp+0x10]
  4a7235:	jae    4a7680 
  4a723b:	cmp    rcx,QWORD PTR [rsp+0x8]
  4a7240:	jae    4a7666 
  4a7246:	mov    rax,QWORD PTR [rsp+0x18]
  4a724b:	mov    BYTE PTR [rax+rcx*1],0x1
  4a724f:	mov    QWORD PTR [rsp+0x60],0x1
  4a7258:	mov    QWORD PTR [rsp+0x68],0x0
  4a7261:	mov    ebx,0x1
  4a7266:	xor    r10d,r10d
  4a7269:	mov    r14,QWORD PTR [rsp+0x28]
  4a726e:	mov    rcx,QWORD PTR [rsp+0x20]
  4a7273:	mov    rdx,r12
  4a7276:	cmp    r11,rdx
  4a7279:	jb     4a7168 
  4a727f:	mov    QWORD PTR [rsp+0x30],r10
  4a7284:	mov    r12,QWORD PTR [rsp+0x118]
  4a728c:	lea    rdi,[rsp+0x148]
  4a7294:	mov    rsi,QWORD PTR [rsp+0x88]
  4a729c:	mov    rdx,rbp
  4a729f:	mov    rcx,r11
  4a72a2:	mov    rbp,r8
  4a72a5:	call   5d8a60 
  4a72aa:	mov    rcx,QWORD PTR [rsp+0x20]
  4a72af:	mov    r8,rbp
  4a72b2:	mov    r14,QWORD PTR [rsp+0x28]
  4a72b7:	cmp    DWORD PTR [rsp+0x148],0x1
  4a72bf:	jne    4a72e1 
  4a72c1:	cmp    r12,QWORD PTR [rsp+0x10]
  4a72c6:	jae    4a769a 
  4a72cc:	cmp    r12,QWORD PTR [rsp+0x8]
  4a72d1:	jae    4a76b4 
  4a72d7:	mov    rax,QWORD PTR [rsp+0x18]
  4a72dc:	mov    BYTE PTR [rax+r12*1],0x1
  4a72e1:	mov    QWORD PTR [rsp+0x70],0x1
  4a72ea:	mov    QWORD PTR [rsp+0x78],0x0
  4a72f3:	mov    ebp,0x1
  4a72f8:	xor    r11d,r11d
  4a72fb:	mov    r10,QWORD PTR [rsp+0x30]
  4a7300:	jmp    4a7168 
  4a7305:	lea    rsi,[rsp+0xc0]
  4a730d:	lea    rdx,[rsp+0x40]
  4a7312:	mov    rdi,r12
  4a7315:	call   600420 
  4a731a:	mov    r8,QWORD PTR [rsp+0xd0]
  4a7322:	mov    r9d,DWORD PTR [rsp+0xd8]
  4a732a:	mov    rdx,QWORD PTR [rsp+0xe0]
  4a7332:	mov    esi,DWORD PTR [rsp+0xe8]
  4a7339:	mov    rax,QWORD PTR [rsp+0xf0]
  4a7341:	mov    ecx,DWORD PTR [rsp+0xf8]
  4a7348:	mov    rdi,QWORD PTR [rsp+0x48]
  4a734d:	test   rdi,rdi
  4a7350:	je     4a73cc 
  4a7352:	mov    r10,QWORD PTR [rsp+0xc0]
  4a735a:	mov    r11,QWORD PTR [rsp+0x40]
  4a735f:	mov    r14d,DWORD PTR [rsp+0xc8]
  4a7367:	mov    rbx,QWORD PTR [r10+0x208]
  4a736e:	mov    ebp,DWORD PTR [r12+0x218]
  4a7376:	xor    r15d,r15d
  4a7379:	nop    DWORD PTR [rax+0x0]
  4a7380:	movzx  r13d,BYTE PTR [r11+r15*1]
  4a7385:	movzx  r13d,WORD PTR [r10+r13*2]
  4a738a:	add    r13,rbx
  4a738d:	mov    r14d,r14d
  4a7390:	mov    r14d,DWORD PTR [r13+r14*4+0x0]
  4a7395:	cmp    r14d,ebp
  4a7398:	jae    4a73a4 
  4a739a:	inc    r15
  4a739d:	cmp    rdi,r15
  4a73a0:	jne    4a7380 
  4a73a2:	jmp    4a73cc 
  4a73a4:	mov    rdi,QWORD PTR [rsp+0x100]
  4a73ac:	cmp    rdi,QWORD PTR [rsp+0x10]
  4a73b1:	jae    4a75b7 
  4a73b7:	cmp    rdi,QWORD PTR [rsp+0x8]
  4a73bc:	jae    4a75c9 
  4a73c2:	mov    r10,QWORD PTR [rsp+0x18]
  4a73c7:	mov    BYTE PTR [r10+rdi*1],0x1
  4a73cc:	mov    rdi,QWORD PTR [rsp+0x58]
  4a73d1:	test   rdi,rdi
  4a73d4:	mov    r13,QWORD PTR [rsp+0x8]
  4a73d9:	mov    rbp,QWORD PTR [rsp+0x10]
  4a73de:	je     4a7421 
  4a73e0:	mov    r10,QWORD PTR [rsp+0x50]
  4a73e5:	mov    r11,QWORD PTR [r8+0x208]
  4a73ec:	mov    ebx,DWORD PTR [r12+0x218]
  4a73f4:	xor    r14d,r14d
  4a73f7:	nop    WORD PTR [rax+rax*1+0x0]
  4a7400:	movzx  r15d,BYTE PTR [r10+r14*1]
  4a7405:	movzx  r15d,WORD PTR [r8+r15*2]
  4a740a:	add    r15,r11
  4a740d:	mov    r9d,r9d
  4a7410:	mov    r9d,DWORD PTR [r15+r9*4]
  4a7414:	cmp    r9d,ebx
  4a7417:	jae    4a742d 
  4a7419:	inc    r14
  4a741c:	cmp    rdi,r14
  4a741f:	jne    4a7400 
  4a7421:	mov    rdi,QWORD PTR [rsp+0x68]
  4a7426:	test   rdi,rdi
  4a7429:	jne    4a745b 
  4a742b:	jmp    4a749e 
  4a742d:	mov    rdi,QWORD PTR [rsp+0x108]
  4a7435:	cmp    rdi,rbp
  4a7438:	jae    4a75b7 
  4a743e:	cmp    rdi,r13
  4a7441:	jae    4a75c9 
  4a7447:	mov    r8,QWORD PTR [rsp+0x18]
  4a744c:	mov    BYTE PTR [r8+rdi*1],0x1
  4a7451:	mov    rdi,QWORD PTR [rsp+0x68]
  4a7456:	test   rdi,rdi
  4a7459:	je     4a749e 
  4a745b:	mov    r8,QWORD PTR [rsp+0x60]
  4a7460:	mov    r9,QWORD PTR [rdx+0x208]
  4a7467:	mov    r10d,DWORD PTR [r12+0x218]
  4a746f:	xor    r11d,r11d
  4a7472:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a7480:	movzx  ebx,BYTE PTR [r8+r11*1]
  4a7485:	movzx  ebx,WORD PTR [rdx+rbx*2]
  4a7489:	add    rbx,r9
  4a748c:	mov    esi,esi
  4a748e:	mov    esi,DWORD PTR [rbx+rsi*4]
  4a7491:	cmp    esi,r10d
  4a7494:	jae    4a74ad 
  4a7496:	inc    r11
  4a7499:	cmp    rdi,r11
  4a749c:	jne    4a7480 
  4a749e:	mov    rdx,QWORD PTR [rsp+0x78]
  4a74a3:	test   rdx,rdx
  4a74a6:	jne    4a74da 
  4a74a8:	jmp    4a7545 
  4a74ad:	mov    rdi,QWORD PTR [rsp+0x110]
  4a74b5:	cmp    rdi,rbp
  4a74b8:	jae    4a75b7 
  4a74be:	cmp    rdi,r13
  4a74c1:	jae    4a75c9 
  4a74c7:	mov    rdx,QWORD PTR [rsp+0x18]
  4a74cc:	mov    BYTE PTR [rdx+rdi*1],0x1
  4a74d0:	mov    rdx,QWORD PTR [rsp+0x78]
  4a74d5:	test   rdx,rdx
  4a74d8:	je     4a7545 
  4a74da:	mov    rsi,QWORD PTR [rsp+0x70]
  4a74df:	mov    rdi,QWORD PTR [rax+0x208]
  4a74e6:	mov    r8d,DWORD PTR [r12+0x218]
  4a74ee:	xor    r9d,r9d
  4a74f1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4a7500:	movzx  r10d,BYTE PTR [rsi+r9*1]
  4a7505:	movzx  r10d,WORD PTR [rax+r10*2]
  4a750a:	add    r10,rdi
  4a750d:	mov    ecx,ecx
  4a750f:	mov    ecx,DWORD PTR [r10+rcx*4]
  4a7513:	cmp    ecx,r8d
  4a7516:	jae    4a7522 
  4a7518:	inc    r9
  4a751b:	cmp    rdx,r9
  4a751e:	jne    4a7500 
  4a7520:	jmp    4a7545 
  4a7522:	mov    rdi,QWORD PTR [rsp+0x118]
  4a752a:	cmp    rdi,rbp
  4a752d:	jae    4a75b7 
  4a7533:	cmp    rdi,r13
  4a7536:	jae    4a75c9 
  4a753c:	mov    rax,QWORD PTR [rsp+0x18]
  4a7541:	mov    BYTE PTR [rax+rdi*1],0x1
  4a7545:	add    rsp,0x168
  4a754c:	pop    rbx
  4a754d:	pop    r12
  4a754f:	pop    r13
  4a7551:	pop    r14
  4a7553:	pop    r15
  4a7555:	pop    rbp
  4a7556:	ret
  4a7557:	mov    rdx,rcx
  4a755a:	lea    rcx,[rip+0x1e0457]        # 6879b8 
  4a7561:	mov    rdi,r15
  4a7564:	mov    rsi,rdx
  4a7567:	call   QWORD PTR [rip+0x1e930b]        # 690878 
  4a756d:	lea    rdx,[rip+0x1e22e4]        # 689858 
  4a7574:	mov    rdi,QWORD PTR [rsp]
  4a7578:	mov    rsi,QWORD PTR [rsp+0x10]
  4a757d:	call   QWORD PTR [rip+0x1e92bd]        # 690840 
  4a7583:	mov    QWORD PTR [rsp],r13
  4a7587:	lea    rdx,[rip+0x1e22ca]        # 689858 
  4a758e:	mov    rdi,QWORD PTR [rsp]
  4a7592:	mov    rsi,QWORD PTR [rsp+0x10]
  4a7597:	call   QWORD PTR [rip+0x1e92a3]        # 690840 
  4a759d:	mov    QWORD PTR [rsp],r13
  4a75a1:	lea    rdx,[rip+0x1e2dc0]        # 68a368 
  4a75a8:	mov    rdi,QWORD PTR [rsp]
  4a75ac:	mov    rsi,QWORD PTR [rsp+0x8]
  4a75b1:	call   QWORD PTR [rip+0x1e9289]        # 690840 
  4a75b7:	lea    rdx,[rip+0x1e229a]        # 689858 
  4a75be:	mov    rsi,QWORD PTR [rsp+0x10]
  4a75c3:	call   QWORD PTR [rip+0x1e9277]        # 690840 
  4a75c9:	lea    rdx,[rip+0x1e2d98]        # 68a368 
  4a75d0:	mov    rsi,QWORD PTR [rsp+0x8]
  4a75d5:	call   QWORD PTR [rip+0x1e9265]        # 690840 
  4a75db:	mov    QWORD PTR [rsp],rax
  4a75df:	lea    rdx,[rip+0x1e2272]        # 689858 
  4a75e6:	mov    rdi,QWORD PTR [rsp]
  4a75ea:	mov    rsi,QWORD PTR [rsp+0x10]
  4a75ef:	call   QWORD PTR [rip+0x1e924b]        # 690840 
  4a75f5:	mov    QWORD PTR [rsp],rax
  4a75f9:	lea    rdx,[rip+0x1e2d68]        # 68a368 
  4a7600:	mov    rdi,QWORD PTR [rsp]
  4a7604:	mov    rsi,QWORD PTR [rsp+0x8]
  4a7609:	call   QWORD PTR [rip+0x1e9231]        # 690840 
  4a760f:	lea    r8,[rip+0x1e53f2]        # 68ca08 
  4a7616:	mov    rsi,rcx
  4a7619:	mov    rdx,rax
  4a761c:	call   QWORD PTR [rip+0x1e93b6]        # 6909d8 
  4a7622:	mov    QWORD PTR [rsp],r10
  4a7626:	lea    rdx,[rip+0x1e222b]        # 689858 
  4a762d:	mov    rdi,QWORD PTR [rsp]
  4a7631:	mov    rsi,QWORD PTR [rsp+0x10]
  4a7636:	call   QWORD PTR [rip+0x1e9204]        # 690840 
  4a763c:	mov    QWORD PTR [rsp],r10
  4a7640:	lea    rdx,[rip+0x1e2d21]        # 68a368 
  4a7647:	mov    rdi,QWORD PTR [rsp]
  4a764b:	mov    rsi,QWORD PTR [rsp+0x8]
  4a7650:	call   QWORD PTR [rip+0x1e91ea]        # 690840 
  4a7656:	lea    r8,[rip+0x1e53c3]        # 68ca20 
  4a765d:	mov    rsi,rcx
  4a7660:	call   QWORD PTR [rip+0x1e9372]        # 6909d8 
  4a7666:	mov    QWORD PTR [rsp],rcx
  4a766a:	lea    rdx,[rip+0x1e2cf7]        # 68a368 
  4a7671:	mov    rdi,QWORD PTR [rsp]
  4a7675:	mov    rsi,QWORD PTR [rsp+0x8]
  4a767a:	call   QWORD PTR [rip+0x1e91c0]        # 690840 
  4a7680:	mov    QWORD PTR [rsp],rcx
  4a7684:	lea    rdx,[rip+0x1e0315]        # 6879a0 
  4a768b:	mov    rdi,QWORD PTR [rsp]
  4a768f:	mov    rsi,QWORD PTR [rsp+0x10]
  4a7694:	call   QWORD PTR [rip+0x1e91a6]        # 690840 
  4a769a:	mov    QWORD PTR [rsp],r12
  4a769e:	lea    rdx,[rip+0x1e02fb]        # 6879a0 
  4a76a5:	mov    rdi,QWORD PTR [rsp]
  4a76a9:	mov    rsi,QWORD PTR [rsp+0x10]
  4a76ae:	call   QWORD PTR [rip+0x1e918c]        # 690840 
  4a76b4:	mov    QWORD PTR [rsp],r12
  4a76b8:	lea    rdx,[rip+0x1e2ca9]        # 68a368 
  4a76bf:	mov    rdi,QWORD PTR [rsp]
  4a76c3:	mov    rsi,QWORD PTR [rsp+0x8]
  4a76c8:	call   QWORD PTR [rip+0x1e9172]        # 690840 
