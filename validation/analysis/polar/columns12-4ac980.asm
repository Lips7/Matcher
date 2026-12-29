
/workspace/scratch/batchlab/profile-on-columns12:     file format elf64-x86-64


Disassembly of section .text:

00000000004ac980 :
  4ac980:	push   rbp
  4ac981:	push   r15
  4ac983:	push   r14
  4ac985:	push   r13
  4ac987:	push   r12
  4ac989:	push   rbx
  4ac98a:	sub    rsp,0x248
  4ac991:	mov    rbx,rcx
  4ac994:	mov    rbp,rdx
  4ac997:	mov    r15,rdi
  4ac99a:	mov    QWORD PTR [rsp+0xa8],r8
  4ac9a2:	mov    QWORD PTR [rsp+0x120],r8
  4ac9aa:	mov    QWORD PTR [rsp+0x138],r9
  4ac9b2:	mov    QWORD PTR [rsp+0x128],r9
  4ac9ba:	mov    QWORD PTR [rsp+0xc0],rdi
  4ac9c2:	mov    DWORD PTR [rsp+0xc8],0x0
  4ac9cd:	mov    QWORD PTR [rsp+0xd0],rdi
  4ac9d5:	mov    DWORD PTR [rsp+0xd8],0x0
  4ac9e0:	mov    QWORD PTR [rsp+0xe0],rdi
  4ac9e8:	mov    DWORD PTR [rsp+0xe8],0x0
  4ac9f3:	mov    QWORD PTR [rsp+0xf0],rdi
  4ac9fb:	mov    DWORD PTR [rsp+0xf8],0x0
  4aca06:	pxor   xmm0,xmm0
  4aca0a:	movdqa XMMWORD PTR [rsp+0x110],xmm0
  4aca13:	movdqa XMMWORD PTR [rsp+0x100],xmm0
  4aca1c:	mov    QWORD PTR [rsp+0x18],0x1
  4aca25:	mov    QWORD PTR [rsp+0x20],0x0
  4aca2e:	mov    QWORD PTR [rsp+0x28],0x1
  4aca37:	mov    QWORD PTR [rsp+0x30],0x0
  4aca40:	mov    QWORD PTR [rsp+0x38],0x1
  4aca49:	mov    QWORD PTR [rsp+0x40],0x0
  4aca52:	mov    QWORD PTR [rsp+0x48],0x1
  4aca5b:	mov    QWORD PTR [rsp+0x50],0x0
  4aca64:	mov    r13,rcx
  4aca67:	shl    r13,0x4
  4aca6b:	add    r13,rdx
  4aca6e:	xor    r11d,r11d
  4aca71:	mov    QWORD PTR [rsp+0xa0],rdx
  4aca79:	mov    DWORD PTR [rsp+0x74],esi
  4aca7d:	mov    QWORD PTR [rsp+0x130],r13
  4aca85:	test   sil,0x1
  4aca89:	je     4accc0 
  4aca8f:	mov    eax,0x4
  4aca94:	xor    r12d,r12d
  4aca97:	movabs rsi,0x8080808080808080
  4acaa1:	lea    r8,[r12*8+0x4]
  4acaa9:	inc    r12
  4acaac:	neg    rax
  4acaaf:	nop
  4acab0:	cmp    QWORD PTR [rsp+r8*2+0x18],0x0
  4acab6:	je     4acae3 
  4acab8:	add    r8,0x8
  4acabc:	lea    rcx,[rax+r12*1]
  4acac0:	inc    rcx
  4acac3:	inc    r12
  4acac6:	cmp    rcx,0x1
  4acaca:	jne    4acab0 
  4acacc:	jmp    4acda0 
  4acad1:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4acae0:	inc    r11
  4acae3:	cmp    rbp,r13
  4acae6:	je     4ad49e 
  4acaec:	mov    rax,rbp
  4acaef:	add    rbp,0x10
  4acaf3:	mov    rcx,QWORD PTR [rax+0x8]
  4acaf7:	lea    rdx,[rcx-0x1]
  4acafb:	cmp    rdx,0xffe
  4acb02:	ja     4acae0 
  4acb04:	mov    rdi,QWORD PTR [rax]
  4acb07:	cmp    BYTE PTR [rdi],0x0
  4acb0a:	js     4accae 
  4acb10:	mov    r14,r11
  4acb13:	mov    edx,ecx
  4acb15:	and    edx,0xfc0
  4acb1b:	lea    r9,[rdi+rdx*1]
  4acb1f:	test   rdx,rdx
  4acb22:	je     4acb72 
  4acb24:	xor    eax,eax
  4acb26:	cs nop WORD PTR [rax+rax*1+0x0]
  4acb30:	lea    r10,[rdi+rax*1]
  4acb34:	movdqu xmm0,XMMWORD PTR [rdi+rax*1]
  4acb39:	movdqu xmm1,XMMWORD PTR [rdi+rax*1+0x10]
  4acb3f:	por    xmm1,xmm0
  4acb43:	movdqu xmm0,XMMWORD PTR [rdi+rax*1+0x20]
  4acb49:	movdqu xmm2,XMMWORD PTR [rdi+rax*1+0x30]
  4acb4f:	por    xmm2,xmm0
  4acb53:	por    xmm2,xmm1
  4acb57:	pmovmskb r11d,xmm2
  4acb5c:	test   r11d,r11d
  4acb5f:	jne    4acc50 
  4acb65:	add    rax,0x40
  4acb69:	add    r10,0x40
  4acb6d:	cmp    r10,r9
  4acb70:	jne    4acb30 
  4acb72:	mov    rax,rcx
  4acb75:	and    rax,0x38
  4acb79:	mov    r11,r14
  4acb7c:	je     4acba3 
  4acb7e:	xor    r10d,r10d
  4acb81:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4acb90:	test   QWORD PTR [r9+r10*1],rsi
  4acb94:	jne    4acc27 
  4acb9a:	add    r10,0x8
  4acb9e:	cmp    rax,r10
  4acba1:	jne    4acb90 
  4acba3:	mov    r10d,ecx
  4acba6:	and    r10d,0x7
  4acbaa:	je     4acae0 
  4acbb0:	cmp    BYTE PTR [r9+rax*1],0x0
  4acbb5:	js     4acc27 
  4acbb7:	cmp    r10d,0x1
  4acbbb:	je     4acae0 
  4acbc1:	cmp    BYTE PTR [r9+rax*1+0x1],0x0
  4acbc7:	js     4acc27 
  4acbc9:	cmp    r10d,0x2
  4acbcd:	je     4acae0 
  4acbd3:	cmp    BYTE PTR [r9+rax*1+0x2],0x0
  4acbd9:	js     4acc27 
  4acbdb:	cmp    r10d,0x3
  4acbdf:	je     4acae0 
  4acbe5:	cmp    BYTE PTR [r9+rax*1+0x3],0x0
  4acbeb:	js     4acc27 
  4acbed:	cmp    r10d,0x4
  4acbf1:	je     4acae0 
  4acbf7:	cmp    BYTE PTR [r9+rax*1+0x4],0x0
  4acbfd:	js     4acc27 
  4acbff:	cmp    r10d,0x5
  4acc03:	je     4acae0 
  4acc09:	cmp    BYTE PTR [r9+rax*1+0x5],0x0
  4acc0f:	js     4acc27 
  4acc11:	cmp    r10d,0x6
  4acc15:	je     4acae0 
  4acc1b:	cmp    BYTE PTR [r9+rax*1+0x6],0x0
  4acc21:	jns    4acae0 
  4acc27:	test   rdx,rdx
  4acc2a:	je     4acc3b 
  4acc2c:	cmp    rdx,rcx
  4acc2f:	je     4acc3b 
  4acc31:	cmp    BYTE PTR [r9],0xc0
  4acc35:	jl     4ad746 
  4acc3b:	and    ecx,0x3f
  4acc3e:	mov    r10,r9
  4acc41:	jmp    4acc71 
  4acc43:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4acc50:	test   rax,rax
  4acc53:	mov    r11,r14
  4acc56:	je     4acc6e 
  4acc58:	cmp    rcx,rax
  4acc5b:	jbe    4acc68 
  4acc5d:	cmp    BYTE PTR [rdi+rax*1],0xc0
  4acc61:	jge    4acc6e 
  4acc63:	jmp    4ad733 
  4acc68:	jne    4ad733 
  4acc6e:	sub    rcx,rax
  4acc71:	mov    DWORD PTR [rsp+r8*2+0xc0],0x0
  4acc7d:	mov    QWORD PTR [rsp+r12*8+0xf8],r11
  4acc85:	inc    r11
  4acc88:	mov    QWORD PTR [rsp+r8*2+0x10],r10
  4acc8d:	mov    QWORD PTR [rsp+r8*2+0x18],rcx
  4acc92:	cmp    r12,0x5
  4acc96:	mov    eax,0x4
  4acc9b:	cmovae rax,r12
  4acc9f:	cmp    r12,0x3
  4acca3:	jbe    4acaa1 
  4acca9:	jmp    4acda0 
  4accae:	mov    r10,rdi
  4accb1:	jmp    4acc71 
  4accb3:	data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4accc0:	mov    edx,0x4
  4accc5:	xor    eax,eax
  4accc7:	lea    rcx,[rax*8+0x4]
  4acccf:	inc    rax
  4accd2:	neg    rdx
  4accd5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4acce0:	cmp    QWORD PTR [rsp+rcx*2+0x18],0x0
  4acce6:	je     4acd10 
  4acce8:	add    rcx,0x8
  4accec:	lea    rdi,[rdx+rax*1]
  4accf0:	inc    rdi
  4accf3:	inc    rax
  4accf6:	cmp    rdi,0x1
  4accfa:	jne    4acce0 
  4accfc:	jmp    4acda0 
  4acd01:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4acd10:	cmp    rbp,r13
  4acd13:	je     4ad49e 
  4acd19:	mov    r9,r11
  4acd1c:	mov    rdi,rbp
  4acd1f:	nop
  4acd20:	mov    rdx,QWORD PTR [rdi+0x8]
  4acd24:	lea    r8,[rdx-0x1]
  4acd28:	cmp    r8,0xffe
  4acd2f:	jbe    4acd50 
  4acd31:	add    rdi,0x10
  4acd35:	inc    r9
  4acd38:	cmp    rdi,r13
  4acd3b:	jne    4acd20 
  4acd3d:	jmp    4ad49e 
  4acd42:	data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4acd50:	mov    r8,QWORD PTR [rdi]
  4acd53:	lea    r11,[r9+0x1]
  4acd57:	mov    DWORD PTR [rsp+rcx*2+0xc0],0x0
  4acd62:	mov    QWORD PTR [rsp+rax*8+0xf8],r9
  4acd6a:	mov    QWORD PTR [rsp+rcx*2+0x10],r8
  4acd6f:	mov    QWORD PTR [rsp+rcx*2+0x18],rdx
  4acd74:	cmp    rax,0x5
  4acd78:	mov    edx,0x4
  4acd7d:	cmovae rdx,rax
  4acd81:	lea    rbp,[rdi+0x10]
  4acd85:	cmp    rax,0x3
  4acd89:	jbe    4accc7 
  4acd8f:	inc    r9
  4acd92:	add    rdi,0x10
  4acd96:	mov    r11,r9
  4acd99:	mov    rbp,rdi
  4acd9c:	nop    DWORD PTR [rax+0x0]
  4acda0:	mov    r14,QWORD PTR [rsp+0x18]
  4acda5:	mov    rdx,QWORD PTR [rsp+0x20]
  4acdaa:	mov    r12,QWORD PTR [rsp+0x28]
  4acdaf:	mov    r8,QWORD PTR [rsp+0x30]
  4acdb4:	mov    r9,QWORD PTR [rsp+0x38]
  4acdb9:	mov    rdi,QWORD PTR [rsp+0x40]
  4acdbe:	mov    rax,QWORD PTR [rsp+0x48]
  4acdc3:	mov    QWORD PTR [rsp+0x98],rax
  4acdcb:	cmp    rdx,r8
  4acdce:	mov    rsi,r8
  4acdd1:	cmovb  rsi,rdx
  4acdd5:	mov    rcx,QWORD PTR [rsp+0x50]
  4acdda:	cmp    rsi,rdi
  4acddd:	mov    QWORD PTR [rsp+0x10],rdi
  4acde2:	cmovae rsi,rdi
  4acde6:	cmp    rsi,rcx
  4acde9:	cmovae rsi,rcx
  4acded:	test   rsi,rsi
  4acdf0:	mov    QWORD PTR [rsp+0x60],r9
  4acdf5:	je     4ad2d0 
  4acdfb:	mov    QWORD PTR [rsp+0x8],r8
  4ace00:	mov    QWORD PTR [rsp+0x148],rbp
  4ace08:	mov    QWORD PTR [rsp+0x150],r11
  4ace10:	mov    r10d,DWORD PTR [rsp+0xc8]
  4ace18:	mov    rdi,QWORD PTR [rsp+0x100]
  4ace20:	mov    r8,QWORD PTR [rsp+0x108]
  4ace28:	mov    r11,rdi
  4ace2b:	shl    r11,0x4
  4ace2f:	mov    rax,QWORD PTR [rsp+0xa0]
  4ace37:	add    r11,rax
  4ace3a:	mov    QWORD PTR [rsp+0x1a8],r11
  4ace42:	mov    r11,r8
  4ace45:	shl    r11,0x4
  4ace49:	add    r11,rax
  4ace4c:	mov    QWORD PTR [rsp+0x1a0],r11
  4ace54:	mov    r11,QWORD PTR [rsp+0x110]
  4ace5c:	mov    r13,r11
  4ace5f:	shl    r13,0x4
  4ace63:	add    r13,rax
  4ace66:	mov    QWORD PTR [rsp+0x188],r13
  4ace6e:	mov    r13,QWORD PTR [rsp+0x118]
  4ace76:	mov    rbp,r13
  4ace79:	shl    rbp,0x4
  4ace7d:	add    rbp,rax
  4ace80:	mov    QWORD PTR [rsp+0x170],rbp
  4ace88:	mov    QWORD PTR [rsp+0x58],rdi
  4ace8d:	lea    rdi,[rdi+rdi*2]
  4ace91:	shl    rdi,0x6
  4ace95:	mov    rax,QWORD PTR [rsp+0x138]
  4ace9d:	add    rdi,rax
  4acea0:	mov    QWORD PTR [rsp+0x190],rdi
  4acea8:	mov    QWORD PTR [rsp+0x1b0],r8
  4aceb0:	lea    rdi,[r8+r8*2]
  4aceb4:	shl    rdi,0x6
  4aceb8:	add    rdi,rax
  4acebb:	mov    QWORD PTR [rsp+0x178],rdi
  4acec3:	mov    QWORD PTR [rsp+0x198],r11
  4acecb:	lea    rdi,[r11+r11*2]
  4acecf:	shl    rdi,0x6
  4aced3:	add    rdi,rax
  4aced6:	mov    QWORD PTR [rsp+0x168],rdi
  4acede:	mov    QWORD PTR [rsp+0x180],r13
  4acee6:	lea    rdi,[r13*2+0x0]
  4aceee:	add    rdi,r13
  4acef1:	shl    rdi,0x6
  4acef5:	add    rdi,rax
  4acef8:	mov    QWORD PTR [rsp+0x160],rdi
  4acf00:	mov    QWORD PTR [rsp+0x140],rsi
  4acf08:	neg    rsi
  4acf0b:	mov    QWORD PTR [rsp+0x1b8],rsi
  4acf13:	neg    ecx
  4acf15:	movzx  eax,cx
  4acf18:	mov    QWORD PTR [rsp+0x158],rax
  4acf20:	mov    r11d,DWORD PTR [rsp+0xd8]
  4acf28:	mov    ebp,DWORD PTR [rsp+0xe8]
  4acf2f:	mov    r8d,DWORD PTR [rsp+0xf8]
  4acf37:	mov    rsi,QWORD PTR [r15+0x208]
  4acf3e:	mov    rcx,rdx
  4acf41:	mov    edx,DWORD PTR [r15+0x218]
  4acf48:	mov    edi,0x1
  4acf4d:	mov    QWORD PTR [rsp+0x78],r9
  4acf52:	mov    QWORD PTR [rsp+0x80],r12
  4acf5a:	mov    QWORD PTR [rsp+0x1c0],r14
  4acf62:	mov    QWORD PTR [rsp+0x88],r14
  4acf6a:	mov    QWORD PTR [rsp+0x90],rcx
  4acf72:	mov    QWORD PTR [rsp+0xb0],rcx
  4acf7a:	mov    rax,QWORD PTR [rsp+0xa8]
  4acf82:	mov    r13,r9
  4acf85:	mov    QWORD PTR [rsp+0x68],r12
  4acf8a:	jmp    4acfb4 
  4acf8c:	nop    DWORD PTR [rax+0x0]
  4acf90:	test   r9b,r9b
  4acf93:	jne    4ad36f 
  4acf99:	mov    rcx,QWORD PTR [rsp+0x1b8]
  4acfa1:	add    rcx,rdi
  4acfa4:	inc    rcx
  4acfa7:	inc    rdi
  4acfaa:	cmp    rcx,0x1
  4acfae:	je     4ad320 
  4acfb4:	mov    rcx,QWORD PTR [rsp+0x1c0]
  4acfbc:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4acfc1:	movzx  ecx,WORD PTR [r15+rcx*2]
  4acfc6:	mov    r9d,r10d
  4acfc9:	add    rcx,rsi
  4acfcc:	mov    r10d,DWORD PTR [rcx+r9*4]
  4acfd0:	movzx  ecx,BYTE PTR [r12+rdi*1-0x1]
  4acfd6:	movzx  ecx,WORD PTR [r15+rcx*2]
  4acfdb:	mov    r9d,r11d
  4acfde:	add    rcx,rsi
  4acfe1:	mov    r11d,DWORD PTR [rcx+r9*4]
  4acfe5:	movzx  ecx,BYTE PTR [r13+rdi*1-0x1]
  4acfeb:	movzx  ecx,WORD PTR [r15+rcx*2]
  4acff0:	mov    r9d,ebp
  4acff3:	add    rcx,rsi
  4acff6:	mov    ebp,DWORD PTR [rcx+r9*4]
  4acffa:	mov    rcx,QWORD PTR [rsp+0x98]
  4ad002:	movzx  ecx,BYTE PTR [rcx+rdi*1-0x1]
  4ad007:	movzx  ecx,WORD PTR [r15+rcx*2]
  4ad00c:	mov    r8d,r8d
  4ad00f:	add    rcx,rsi
  4ad012:	mov    r8d,DWORD PTR [rcx+r8*4]
  4ad016:	cmp    r8d,edx
  4ad019:	jae    4ad030 
  4ad01b:	cmp    ebp,edx
  4ad01d:	jae    4ad030 
  4ad01f:	cmp    r10d,edx
  4ad022:	jae    4ad030 
  4ad024:	cmp    r11d,edx
  4ad027:	jb     4acf99 
  4ad02d:	nop    DWORD PTR [rax]
  4ad030:	cmp    r10d,edx
  4ad033:	jae    4ad050 
  4ad035:	xor    r9d,r9d
  4ad038:	cmp    r11d,DWORD PTR [r15+0x218]
  4ad03f:	jae    4ad0ef 
  4ad045:	jmp    4ad165 
  4ad04a:	nop    WORD PTR [rax+rax*1+0x0]
  4ad050:	mov    r14,QWORD PTR [rsp+0x58]
  4ad055:	cmp    r14,rbx
  4ad058:	jae    4ad70e 
  4ad05e:	mov    rcx,QWORD PTR [rsp+0x1a8]
  4ad066:	mov    r9,QWORD PTR [rcx+0x8]
  4ad06a:	mov    rcx,QWORD PTR [rax+r14*8]
  4ad06e:	lea    r12,[rcx+0x1]
  4ad072:	mov    QWORD PTR [rax+r14*8],r12
  4ad076:	cmp    rcx,0x18
  4ad07a:	jae    4ad6f4 
  4ad080:	sub    r9d,DWORD PTR [rsp+0xb0]
  4ad088:	add    r9d,edi
  4ad08b:	mov    r14,QWORD PTR [rsp+0x190]
  4ad093:	mov    DWORD PTR [r14+rcx*8],r10d
  4ad097:	mov    WORD PTR [r14+rcx*8+0x4],r9w
  4ad09d:	cmp    r12,0x18
  4ad0a1:	jne    4ad0de 
  4ad0a3:	mov    r9b,0x1
  4ad0a6:	mov    ecx,0x1
  4ad0ab:	mov    QWORD PTR [rsp+0x88],rcx
  4ad0b3:	mov    QWORD PTR [rsp+0x90],0x0
  4ad0bf:	mov    QWORD PTR [rsp+0xb0],0x0
  4ad0cb:	mov    r12,QWORD PTR [rsp+0x68]
  4ad0d0:	cmp    r11d,DWORD PTR [r15+0x218]
  4ad0d7:	jae    4ad0ef 
  4ad0d9:	jmp    4ad165 
  4ad0de:	xor    r9d,r9d
  4ad0e1:	mov    r12,QWORD PTR [rsp+0x68]
  4ad0e6:	cmp    r11d,DWORD PTR [r15+0x218]
  4ad0ed:	jb     4ad165 
  4ad0ef:	mov    r14,QWORD PTR [rsp+0x1b0]
  4ad0f7:	cmp    r14,rbx
  4ad0fa:	jae    4ad709 
  4ad100:	mov    rcx,QWORD PTR [rsp+0x1a0]
  4ad108:	mov    r13,QWORD PTR [rcx+0x8]
  4ad10c:	mov    rcx,QWORD PTR [rax+r14*8]
  4ad110:	lea    r12,[rcx+0x1]
  4ad114:	mov    QWORD PTR [rax+r14*8],r12
  4ad118:	cmp    rcx,0x17
  4ad11c:	ja     4ad6f4 
  4ad122:	sub    r13d,DWORD PTR [rsp+0x8]
  4ad127:	add    r13d,edi
  4ad12a:	mov    r14,QWORD PTR [rsp+0x178]
  4ad132:	mov    DWORD PTR [r14+rcx*8],r11d
  4ad136:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4ad13c:	cmp    r12,0x18
  4ad140:	mov    r13,QWORD PTR [rsp+0x60]
  4ad145:	mov    r12,QWORD PTR [rsp+0x68]
  4ad14a:	jne    4ad165 
  4ad14c:	mov    r9b,0x1
  4ad14f:	mov    ecx,0x1
  4ad154:	mov    QWORD PTR [rsp+0x80],rcx
  4ad15c:	mov    QWORD PTR [rsp+0x8],0x0
  4ad165:	cmp    ebp,DWORD PTR [r15+0x218]
  4ad16c:	jb     4ad1e1 
  4ad16e:	mov    r14,QWORD PTR [rsp+0x198]
  4ad176:	cmp    r14,rbx
  4ad179:	jae    4ad709 
  4ad17f:	mov    rcx,QWORD PTR [rsp+0x188]
  4ad187:	mov    r13,QWORD PTR [rcx+0x8]
  4ad18b:	mov    rcx,QWORD PTR [rax+r14*8]
  4ad18f:	lea    r12,[rcx+0x1]
  4ad193:	mov    QWORD PTR [rax+r14*8],r12
  4ad197:	cmp    rcx,0x17
  4ad19b:	ja     4ad6f4 
  4ad1a1:	sub    r13d,DWORD PTR [rsp+0x10]
  4ad1a6:	add    r13d,edi
  4ad1a9:	mov    r14,QWORD PTR [rsp+0x168]
  4ad1b1:	mov    DWORD PTR [r14+rcx*8],ebp
  4ad1b5:	mov    WORD PTR [r14+rcx*8+0x4],r13w
  4ad1bb:	cmp    r12,0x18
  4ad1bf:	mov    r13,QWORD PTR [rsp+0x60]
  4ad1c4:	mov    r12,QWORD PTR [rsp+0x68]
  4ad1c9:	jne    4ad1e1 
  4ad1cb:	mov    r9b,0x1
  4ad1ce:	mov    ecx,0x1
  4ad1d3:	mov    QWORD PTR [rsp+0x78],rcx
  4ad1d8:	mov    QWORD PTR [rsp+0x10],0x0
  4ad1e1:	cmp    r8d,DWORD PTR [r15+0x218]
  4ad1e8:	jb     4acf90 
  4ad1ee:	mov    r14,QWORD PTR [rsp+0x180]
  4ad1f6:	cmp    r14,rbx
  4ad1f9:	jae    4ad709 
  4ad1ff:	mov    rcx,QWORD PTR [rsp+0x170]
  4ad207:	mov    r13,QWORD PTR [rcx+0x8]
  4ad20b:	mov    rcx,QWORD PTR [rax+r14*8]
  4ad20f:	lea    r12,[rcx+0x1]
  4ad213:	mov    QWORD PTR [rax+r14*8],r12
  4ad217:	cmp    rcx,0x17
  4ad21b:	ja     4ad6f4 
  4ad221:	mov    rax,QWORD PTR [rsp+0x158]
  4ad229:	add    eax,edi
  4ad22b:	add    r13d,eax
  4ad22e:	mov    rax,QWORD PTR [rsp+0x160]
  4ad236:	mov    DWORD PTR [rax+rcx*8],r8d
  4ad23a:	mov    WORD PTR [rax+rcx*8+0x4],r13w
  4ad240:	cmp    r12,0x18
  4ad244:	mov    rax,QWORD PTR [rsp+0xa8]
  4ad24c:	mov    r13,QWORD PTR [rsp+0x60]
  4ad251:	mov    r12,QWORD PTR [rsp+0x68]
  4ad256:	jne    4acf90 
  4ad25c:	mov    r14,QWORD PTR [rsp+0x88]
  4ad264:	mov    QWORD PTR [rsp+0x18],r14
  4ad269:	mov    rdx,QWORD PTR [rsp+0x90]
  4ad271:	mov    QWORD PTR [rsp+0x20],rdx
  4ad276:	mov    rax,QWORD PTR [rsp+0x8]
  4ad27b:	mov    QWORD PTR [rsp+0x30],rax
  4ad280:	mov    r12,QWORD PTR [rsp+0x80]
  4ad288:	mov    QWORD PTR [rsp+0x28],r12
  4ad28d:	mov    rcx,QWORD PTR [rsp+0x10]
  4ad292:	mov    QWORD PTR [rsp+0x40],rcx
  4ad297:	mov    rsi,QWORD PTR [rsp+0x78]
  4ad29c:	mov    QWORD PTR [rsp+0x38],rsi
  4ad2a1:	mov    QWORD PTR [rsp+0x48],0x1
  4ad2aa:	mov    QWORD PTR [rsp+0x50],0x0
  4ad2b3:	mov    eax,0x1
  4ad2b8:	mov    QWORD PTR [rsp+0x98],rax
  4ad2c0:	jmp    4ad3b4 
  4ad2c5:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad2d0:	xor    edi,edi
  4ad2d2:	mov    rcx,QWORD PTR [rsp+0x10]
  4ad2d7:	mov    esi,DWORD PTR [rsp+0x74]
  4ad2db:	test   rdx,rdx
  4ad2de:	jne    4ad402 
  4ad2e4:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad2f0:	test   r8,r8
  4ad2f3:	jne    4ad424 
  4ad2f9:	test   rcx,rcx
  4ad2fc:	jne    4ad449 
  4ad302:	mov    rdx,QWORD PTR [rsp+0x50]
  4ad307:	test   rdx,rdx
  4ad30a:	jne    4ad478 
  4ad310:	jmp    4aca85 
  4ad315:	data16 cs nop WORD PTR [rax+rax*1+0x0]
  4ad320:	mov    r14,QWORD PTR [rsp+0x88]
  4ad328:	mov    QWORD PTR [rsp+0x18],r14
  4ad32d:	mov    rdx,QWORD PTR [rsp+0x90]
  4ad335:	mov    QWORD PTR [rsp+0x20],rdx
  4ad33a:	mov    rax,QWORD PTR [rsp+0x8]
  4ad33f:	mov    QWORD PTR [rsp+0x30],rax
  4ad344:	mov    r12,QWORD PTR [rsp+0x80]
  4ad34c:	mov    QWORD PTR [rsp+0x28],r12
  4ad351:	mov    rcx,QWORD PTR [rsp+0x10]
  4ad356:	mov    QWORD PTR [rsp+0x40],rcx
  4ad35b:	mov    rsi,QWORD PTR [rsp+0x78]
  4ad360:	mov    QWORD PTR [rsp+0x38],rsi
  4ad365:	mov    rdi,QWORD PTR [rsp+0x140]
  4ad36d:	jmp    4ad3b4 
  4ad36f:	mov    r14,QWORD PTR [rsp+0x88]
  4ad377:	mov    QWORD PTR [rsp+0x18],r14
  4ad37c:	mov    rdx,QWORD PTR [rsp+0x90]
  4ad384:	mov    QWORD PTR [rsp+0x20],rdx
  4ad389:	mov    rax,QWORD PTR [rsp+0x8]
  4ad38e:	mov    QWORD PTR [rsp+0x30],rax
  4ad393:	mov    r12,QWORD PTR [rsp+0x80]
  4ad39b:	mov    QWORD PTR [rsp+0x28],r12
  4ad3a0:	mov    rcx,QWORD PTR [rsp+0x10]
  4ad3a5:	mov    QWORD PTR [rsp+0x40],rcx
  4ad3aa:	mov    rsi,QWORD PTR [rsp+0x78]
  4ad3af:	mov    QWORD PTR [rsp+0x38],rsi
  4ad3b4:	mov    DWORD PTR [rsp+0xc8],r10d
  4ad3bc:	mov    DWORD PTR [rsp+0xd8],r11d
  4ad3c4:	mov    DWORD PTR [rsp+0xe8],ebp
  4ad3cb:	mov    DWORD PTR [rsp+0xf8],r8d
  4ad3d3:	mov    QWORD PTR [rsp+0x60],rsi
  4ad3d8:	mov    esi,DWORD PTR [rsp+0x74]
  4ad3dc:	mov    r13,QWORD PTR [rsp+0x130]
  4ad3e4:	mov    r11,QWORD PTR [rsp+0x150]
  4ad3ec:	mov    rbp,QWORD PTR [rsp+0x148]
  4ad3f4:	mov    r8,QWORD PTR [rsp+0x8]
  4ad3f9:	test   rdx,rdx
  4ad3fc:	je     4ad2f0 
  4ad402:	mov    rax,rdx
  4ad405:	sub    rax,rdi
  4ad408:	jb     4ad6bf 
  4ad40e:	add    r14,rdi
  4ad411:	mov    QWORD PTR [rsp+0x18],r14
  4ad416:	mov    QWORD PTR [rsp+0x20],rax
  4ad41b:	test   r8,r8
  4ad41e:	je     4ad2f9 
  4ad424:	mov    rax,r8
  4ad427:	mov    rdx,r8
  4ad42a:	sub    rax,rdi
  4ad42d:	jb     4ad6bf 
  4ad433:	add    r12,rdi
  4ad436:	mov    QWORD PTR [rsp+0x28],r12
  4ad43b:	mov    QWORD PTR [rsp+0x30],rax
  4ad440:	test   rcx,rcx
  4ad443:	je     4ad302 
  4ad449:	mov    rax,rcx
  4ad44c:	mov    rdx,rcx
  4ad44f:	sub    rax,rdi
  4ad452:	jb     4ad6bf 
  4ad458:	mov    rcx,QWORD PTR [rsp+0x60]
  4ad45d:	add    rcx,rdi
  4ad460:	mov    QWORD PTR [rsp+0x38],rcx
  4ad465:	mov    QWORD PTR [rsp+0x40],rax
  4ad46a:	mov    rdx,QWORD PTR [rsp+0x50]
  4ad46f:	test   rdx,rdx
  4ad472:	je     4aca85 
  4ad478:	mov    rax,rdx
  4ad47b:	sub    rax,rdi
  4ad47e:	jb     4ad6bf 
  4ad484:	mov    r14,QWORD PTR [rsp+0x98]
  4ad48c:	add    r14,rdi
  4ad48f:	mov    QWORD PTR [rsp+0x48],r14
  4ad494:	mov    QWORD PTR [rsp+0x50],rax
  4ad499:	jmp    4aca85 
  4ad49e:	movups xmm0,XMMWORD PTR [rsp+0xc0]
  4ad4a6:	movups xmm1,XMMWORD PTR [rsp+0xd0]
  4ad4ae:	movups xmm2,XMMWORD PTR [rsp+0xe0]
  4ad4b6:	movups xmm3,XMMWORD PTR [rsp+0xf0]
  4ad4be:	movups XMMWORD PTR [rsp+0x230],xmm3
  4ad4c6:	movups XMMWORD PTR [rsp+0x220],xmm2
  4ad4ce:	movups XMMWORD PTR [rsp+0x210],xmm1
  4ad4d6:	movups XMMWORD PTR [rsp+0x200],xmm0
  4ad4de:	mov    QWORD PTR [rsp+0x240],0x0
  4ad4ea:	xor    r12d,r12d
  4ad4ed:	jmp    4ad4fd 
  4ad4ef:	nop
  4ad4f0:	inc    r12
  4ad4f3:	cmp    r12,0x4
  4ad4f7:	je     4ad6ad 
  4ad4fd:	mov    rax,r12
  4ad500:	shl    rax,0x4
  4ad504:	lea    rdx,[rsp+0x200]
  4ad50c:	mov    rcx,QWORD PTR [rdx+rax*1]
  4ad510:	mov    edx,DWORD PTR [rdx+rax*1+0x8]
  4ad514:	mov    QWORD PTR [rsp+0xb8],r12
  4ad51c:	mov    r8,QWORD PTR [rsp+rax*1+0x20]
  4ad521:	cmp    r8,0x40
  4ad525:	jb     4ad5e0 
  4ad52b:	mov    rsi,QWORD PTR [r15+0x2b0]
  4ad532:	add    rsi,QWORD PTR [r15+0x270]
  4ad539:	mov    rdi,r8
  4ad53c:	shr    rdi,0x2
  4ad540:	cmp    rsi,rdi
  4ad543:	ja     4ad5e9 
  4ad549:	cmp    QWORD PTR [r15+0x298],0x0
  4ad551:	jne    4ad5e9 
  4ad557:	mov    rdi,QWORD PTR [rsp+r12*8+0x100]
  4ad55f:	mov    QWORD PTR [rsp+0x1c8],rdi
  4ad567:	cmp    rdi,rbx
  4ad56a:	jae    4ad723 
  4ad570:	shl    rdi,0x4
  4ad574:	mov    rax,QWORD PTR [rsp+0xa0]
  4ad57c:	mov    rsi,QWORD PTR [rax+rdi*1]
  4ad580:	mov    rdx,QWORD PTR [rax+rdi*1+0x8]
  4ad585:	mov    rcx,rdx
  4ad588:	sub    rcx,r8
  4ad58b:	lea    rax,[rsp+0x120]
  4ad593:	mov    QWORD PTR [rsp+0x1d0],rax
  4ad59b:	lea    rax,[rsp+0xb8]
  4ad5a3:	mov    QWORD PTR [rsp+0x1d8],rax
  4ad5ab:	lea    rax,[rsp+0x1c8]
  4ad5b3:	mov    QWORD PTR [rsp+0x1e0],rax
  4ad5bb:	mov    QWORD PTR [rsp+0x1e8],r15
  4ad5c3:	mov    rdi,r15
  4ad5c6:	lea    r8,[rsp+0x1d0]
  4ad5ce:	lea    r9,[rip+0x1da4b3]        # 687a88 
  4ad5d5:	call   6003c0 
  4ad5da:	jmp    4ad4f0 
  4ad5df:	nop
  4ad5e0:	test   r8,r8
  4ad5e3:	je     4ad4f0 
  4ad5e9:	add    rax,rsp
  4ad5ec:	add    rax,0x18
  4ad5f0:	mov    rsi,QWORD PTR [rax]
  4ad5f3:	mov    r9d,0x1
  4ad5f9:	nop    DWORD PTR [rax+0x0]
  4ad600:	movzx  eax,BYTE PTR [rsi+r9*1-0x1]
  4ad606:	movzx  eax,WORD PTR [rcx+rax*2]
  4ad60a:	add    rax,QWORD PTR [rcx+0x208]
  4ad611:	mov    edx,edx
  4ad613:	mov    edx,DWORD PTR [rax+rdx*4]
  4ad616:	cmp    edx,DWORD PTR [r15+0x218]
  4ad61d:	jb     4ad69c 
  4ad61f:	mov    rax,QWORD PTR [rsp+0xb8]
  4ad627:	mov    rdi,QWORD PTR [rsp+rax*8+0x100]
  4ad62f:	cmp    rdi,rbx
  4ad632:	jae    4ad6e4 
  4ad638:	mov    r10,rdi
  4ad63b:	shl    r10,0x4
  4ad63f:	mov    r11,QWORD PTR [rsp+0xa0]
  4ad647:	mov    r10,QWORD PTR [r11+r10*1+0x8]
  4ad64c:	shl    rax,0x4
  4ad650:	mov    rbp,QWORD PTR [rsp+rax*1+0x20]
  4ad655:	mov    r14,QWORD PTR [rsp+0x120]
  4ad65d:	mov    r11,QWORD PTR [rsp+0x128]
  4ad665:	mov    rax,QWORD PTR [r14+rdi*8]
  4ad669:	lea    r13,[rax+0x1]
  4ad66d:	mov    QWORD PTR [r14+rdi*8],r13
  4ad671:	cmp    rax,0x18
  4ad675:	jae    4ad6cf 
  4ad677:	sub    r10d,ebp
  4ad67a:	add    r10d,r9d
  4ad67d:	lea    rdi,[rdi+rdi*2]
  4ad681:	shl    rdi,0x6
  4ad685:	add    r11,rdi
  4ad688:	mov    DWORD PTR [r11+rax*8],edx
  4ad68c:	mov    WORD PTR [r11+rax*8+0x4],r10w
  4ad692:	cmp    r13,0x18
  4ad696:	je     4ad4f0 
  4ad69c:	cmp    r8,r9
  4ad69f:	je     4ad4f0 
  4ad6a5:	inc    r9
  4ad6a8:	jmp    4ad600 
  4ad6ad:	add    rsp,0x248
  4ad6b4:	pop    rbx
  4ad6b5:	pop    r12
  4ad6b7:	pop    r13
  4ad6b9:	pop    r14
  4ad6bb:	pop    r15
  4ad6bd:	pop    rbp
  4ad6be:	ret
  4ad6bf:	lea    rcx,[rip+0x1da2f2]        # 6879b8 
  4ad6c6:	mov    rsi,rdx
  4ad6c9:	call   QWORD PTR [rip+0x1e31a9]        # 690878 
  4ad6cf:	lea    rdx,[rip+0x1dc212]        # 6898e8 
  4ad6d6:	mov    esi,0x18
  4ad6db:	mov    rdi,rax
  4ad6de:	call   QWORD PTR [rip+0x1e315c]        # 690840 
  4ad6e4:	lea    rdx,[rip+0x1dc16d]        # 689858 
  4ad6eb:	mov    rsi,rbx
  4ad6ee:	call   QWORD PTR [rip+0x1e314c]        # 690840 
  4ad6f4:	lea    rdx,[rip+0x1dc1ed]        # 6898e8 
  4ad6fb:	mov    esi,0x18
  4ad700:	mov    rdi,rcx
  4ad703:	call   QWORD PTR [rip+0x1e3137]        # 690840 
  4ad709:	mov    QWORD PTR [rsp+0x58],r14
  4ad70e:	lea    rdx,[rip+0x1dc143]        # 689858 
  4ad715:	mov    rdi,QWORD PTR [rsp+0x58]
  4ad71a:	mov    rsi,rbx
  4ad71d:	call   QWORD PTR [rip+0x1e311d]        # 690840 
  4ad723:	lea    rdx,[rip+0x1da2a6]        # 6879d0 
  4ad72a:	mov    rsi,rbx
  4ad72d:	call   QWORD PTR [rip+0x1e310d]        # 690840 
  4ad733:	lea    r8,[rip+0x1df2ce]        # 68ca08 
  4ad73a:	mov    rsi,rcx
  4ad73d:	mov    rdx,rax
  4ad740:	call   QWORD PTR [rip+0x1e3292]        # 6909d8 
  4ad746:	lea    r8,[rip+0x1df2d3]        # 68ca20 
  4ad74d:	mov    rsi,rcx
  4ad750:	call   QWORD PTR [rip+0x1e3282]        # 6909d8 
