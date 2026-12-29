
/workspace/scratch/batchlab/profile-on-views11:     file format elf6


Disassembly of section .text:

0000000000551ac0 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5lanes10
  551ac0:	push   rbp
  551ac1:	push   r15
  551ac3:	push   r14
  551ac5:	push   r13
  551ac7:	push   r12
  551ac9:	push   rbx
  551aca:	sub    rsp,0x68
  551ace:	mov    r9,rdx
  551ad1:	mov    QWORD PTR [rsp+0x58],rsi
  551ad6:	xor    eax,eax
  551ad8:	sub    rdx,rcx
  551adb:	cmovae rax,rdx
  551adf:	movabs rcx,0xaaaaaaaaaaaaaaab
  551ae9:	mul    rcx
  551aec:	mov    r12,rdx
  551aef:	shr    r12,0x2
  551af3:	lea    rcx,[r12+r12*4]
  551af7:	mov    rax,r9
  551afa:	mov    QWORD PTR [rsp+0x40],rcx
  551aff:	sub    rax,rcx
  551b02:	mov    QWORD PTR [rsp+0x48],rax
  551b07:	cmp    rax,r9
  551b0a:	ja     55204c <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551b10:	lea    rax,[r12+r12*1]
  551b14:	mov    rdx,rax
  551b17:	cmp    rax,r9
  551b1a:	ja     552063 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551b20:	lea    rax,[r12+r12*2]
  551b24:	mov    QWORD PTR [rsp+0x38],rax
  551b29:	cmp    rax,r9
  551b2c:	ja     552079 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551b32:	lea    rax,[r12*4+0x0]
  551b3a:	mov    QWORD PTR [rsp+0x30],rax
  551b3f:	cmp    rax,r9
  551b42:	ja     552091 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551b48:	lea    rax,[r12+r12*4]
  551b4c:	cmp    rax,r9
  551b4f:	ja     5520a9 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551b55:	xor    eax,eax
  551b57:	cmp    QWORD PTR [rsp+0x48],0x0
  551b5d:	je     55203d <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551b63:	mov    rcx,QWORD PTR [rsp+0x58]
  551b68:	add    QWORD PTR [rsp+0x30],rcx
  551b6d:	add    QWORD PTR [rsp+0x38],rcx
  551b72:	mov    r9,rdx
  551b75:	add    r9,rcx
  551b78:	add    r12,rcx
  551b7b:	add    QWORD PTR [rsp+0x40],rcx
  551b80:	mov    ebp,DWORD PTR [rdi+0x218]
  551b86:	mov    rcx,QWORD PTR [r8]
  551b89:	mov    QWORD PTR [rsp+0x8],rcx
  551b8e:	mov    rcx,QWORD PTR [r8+0x8]
  551b92:	mov    QWORD PTR [rsp+0x28],rcx
  551b97:	mov    rcx,QWORD PTR [r8+0x10]
  551b9b:	mov    QWORD PTR [rsp+0x20],rcx
  551ba0:	mov    rcx,QWORD PTR [r8+0x18]
  551ba4:	mov    QWORD PTR [rsp+0x18],rcx
  551ba9:	mov    rcx,QWORD PTR [r8+0x20]
  551bad:	mov    QWORD PTR [rsp+0x10],rcx
  551bb2:	mov    rcx,QWORD PTR [r8+0x28]
  551bb6:	mov    QWORD PTR [rsp],rcx
  551bba:	mov    r15,QWORD PTR [rdi+0x208]
  551bc1:	xor    r10d,r10d
  551bc4:	xor    ebx,ebx
  551bc6:	xor    r14d,r14d
  551bc9:	xor    r11d,r11d
  551bcc:	xor    ecx,ecx
  551bce:	xor    esi,esi
  551bd0:	mov    QWORD PTR [rsp+0x50],r9
  551bd5:	mov    QWORD PTR [rsp+0x60],r12
  551bda:	jmp    551bf3 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551bdc:	nop    DWORD PTR [rax+0x0]
  551be0:	inc    rsi
  551be3:	cmp    QWORD PTR [rsp+0x48],rsi
  551be8:	mov    r12,QWORD PTR [rsp+0x60]
  551bed:	je     552037 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551bf3:	mov    rdx,QWORD PTR [rsp+0x58]
  551bf8:	movzx  edx,BYTE PTR [rdx+rsi*1]
  551bfc:	movzx  edx,WORD PTR [rdi+rdx*2]
  551c00:	mov    eax,eax
  551c02:	add    rdx,r15
  551c05:	mov    eax,DWORD PTR [rdx+rax*4]
  551c08:	movzx  edx,BYTE PTR [r12+rsi*1]
  551c0d:	movzx  edx,WORD PTR [rdi+rdx*2]
  551c11:	mov    r8d,r10d
  551c14:	add    rdx,r15
  551c17:	mov    r10d,DWORD PTR [rdx+r8*4]
  551c1b:	movzx  edx,BYTE PTR [r9+rsi*1]
  551c20:	movzx  edx,WORD PTR [rdi+rdx*2]
  551c24:	mov    r8d,ebx
  551c27:	add    rdx,r15
  551c2a:	mov    ebx,DWORD PTR [rdx+r8*4]
  551c2e:	mov    rdx,QWORD PTR [rsp+0x38]
  551c33:	movzx  edx,BYTE PTR [rdx+rsi*1]
  551c37:	movzx  edx,WORD PTR [rdi+rdx*2]
  551c3b:	mov    r8d,r14d
  551c3e:	add    rdx,r15
  551c41:	mov    r14d,DWORD PTR [rdx+r8*4]
  551c45:	mov    rdx,QWORD PTR [rsp+0x30]
  551c4a:	movzx  edx,BYTE PTR [rdx+rsi*1]
  551c4e:	movzx  edx,WORD PTR [rdi+rdx*2]
  551c52:	mov    r8d,r11d
  551c55:	add    rdx,r15
  551c58:	mov    r11d,DWORD PTR [rdx+r8*4]
  551c5c:	mov    rdx,QWORD PTR [rsp+0x40]
  551c61:	movzx  edx,BYTE PTR [rdx+rsi*1]
  551c65:	movzx  edx,WORD PTR [rdi+rdx*2]
  551c69:	add    rdx,r15
  551c6c:	mov    ecx,ecx
  551c6e:	mov    ecx,DWORD PTR [rdx+rcx*4]
  551c71:	cmp    eax,ebp
  551c73:	jae    551c90 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551c75:	cmp    r10d,ebp
  551c78:	jae    551c90 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551c7a:	cmp    ebx,ebp
  551c7c:	jae    551c90 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551c7e:	cmp    r14d,ebp
  551c81:	jae    551c90 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551c83:	cmp    r11d,ebp
  551c86:	jae    551c90 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551c88:	cmp    ecx,ebp
  551c8a:	jb     551be0 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551c90:	mov    rdx,QWORD PTR [rsp+0x8]
  551c95:	mov    r9d,DWORD PTR [rdx+0x218]
  551c9c:	cmp    eax,r9d
  551c9f:	jb     551d05 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551ca1:	mov    rdx,QWORD PTR [rsp+0x18]
  551ca6:	mov    r12,QWORD PTR [rdx]
  551ca9:	lea    r13,[rsi+r12*1]
  551cad:	inc    r13
  551cb0:	mov    rdx,QWORD PTR [rsp+0x10]
  551cb5:	mov    r8,QWORD PTR [rdx]
  551cb8:	cmp    r13,r8
  551cbb:	jbe    551d05 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551cbd:	mov    rdx,QWORD PTR [rsp]
  551cc1:	mov    r9,QWORD PTR [rdx+0x3ff0]
  551cc8:	cmp    r9,0x155
  551ccf:	je     55203b <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551cd5:	jae    5520c1 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551cdb:	sub    r12d,r8d
  551cde:	lea    r8d,[rsi+r12*1]
  551ce2:	inc    r8d
  551ce5:	mov    rdx,QWORD PTR [rsp]
  551ce9:	mov    DWORD PTR [rdx+r9*8],eax
  551ced:	mov    DWORD PTR [rdx+r9*8+0x4],r8d
  551cf2:	inc    QWORD PTR [rdx+0x3ff0]
  551cf9:	mov    rdx,QWORD PTR [rsp+0x8]
  551cfe:	mov    r9d,DWORD PTR [rdx+0x218]
  551d05:	cmp    r10d,r9d
  551d08:	jb     551da0 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551d0e:	mov    rdx,QWORD PTR [rsp+0x28]
  551d13:	mov    r8,QWORD PTR [rdx]
  551d16:	mov    rdx,QWORD PTR [rsp+0x20]
  551d1b:	mov    r12,QWORD PTR [rdx]
  551d1e:	sub    r8,r12
  551d21:	cmp    rsi,r8
  551d24:	jb     551da0 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551d26:	mov    rdx,QWORD PTR [rsp+0x18]
  551d2b:	add    r12,QWORD PTR [rdx]
  551d2e:	lea    r13,[rsi+r12*1]
  551d32:	inc    r13
  551d35:	mov    rdx,QWORD PTR [rsp+0x10]
  551d3a:	mov    r8,QWORD PTR [rdx]
  551d3d:	cmp    r13,r8
  551d40:	jbe    551da0 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551d42:	mov    rdx,QWORD PTR [rsp]
  551d46:	mov    r9,QWORD PTR [rdx+0x3ff8]
  551d4d:	cmp    r9,0x155
  551d54:	je     55203b <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551d5a:	jae    5520c1 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551d60:	sub    r12,r8
  551d63:	lea    r8,[rsi+r12*1]
  551d67:	inc    r8
  551d6a:	mov    rdx,QWORD PTR [rsp]
  551d6e:	mov    DWORD PTR [rdx+r9*8+0xaa8],r10d
  551d76:	mov    DWORD PTR [rdx+r9*8+0xaac],r8d
  551d7e:	inc    QWORD PTR [rdx+0x3ff8]
  551d85:	mov    rdx,QWORD PTR [rsp+0x8]
  551d8a:	mov    r9d,DWORD PTR [rdx+0x218]
  551d91:	data16 data16 data16 data16 data16 cs nop WORD PTR [rax+ra
  551da0:	cmp    ebx,r9d
  551da3:	jb     551e40 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551da9:	mov    rdx,QWORD PTR [rsp+0x28]
  551dae:	mov    r8,QWORD PTR [rdx]
  551db1:	mov    rdx,QWORD PTR [rsp+0x20]
  551db6:	mov    r12,QWORD PTR [rdx]
  551db9:	sub    r8,r12
  551dbc:	cmp    rsi,r8
  551dbf:	jb     551e40 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551dc1:	mov    rdx,QWORD PTR [rsp+0x18]
  551dc6:	mov    r13,QWORD PTR [rdx]
  551dc9:	lea    r8,[r12*2+0x0]
  551dd1:	add    r8,r13
  551dd4:	lea    rdx,[rsi+r8*1]
  551dd8:	inc    rdx
  551ddb:	mov    r8,QWORD PTR [rsp+0x10]
  551de0:	mov    r8,QWORD PTR [r8]
  551de3:	cmp    rdx,r8
  551de6:	jbe    551e40 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551de8:	mov    rdx,QWORD PTR [rsp]
  551dec:	mov    r9,QWORD PTR [rdx+0x4000]
  551df3:	cmp    r9,0x155
  551dfa:	je     55203b <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551e00:	jae    5520c1 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551e06:	lea    edx,[r13+r12*2+0x0]
  551e0b:	sub    edx,r8d
  551e0e:	add    edx,esi
  551e10:	inc    edx
  551e12:	mov    r8,QWORD PTR [rsp]
  551e16:	mov    DWORD PTR [r8+r9*8+0x1550],ebx
  551e1e:	mov    DWORD PTR [r8+r9*8+0x1554],edx
  551e26:	inc    QWORD PTR [r8+0x4000]
  551e2d:	mov    rdx,QWORD PTR [rsp+0x8]
  551e32:	mov    r9d,DWORD PTR [rdx+0x218]
  551e39:	nop    DWORD PTR [rax+0x0]
  551e40:	cmp    r14d,r9d
  551e43:	jb     551ef0 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551e49:	mov    rdx,QWORD PTR [rsp+0x28]
  551e4e:	mov    rdx,QWORD PTR [rdx]
  551e51:	mov    r8,QWORD PTR [rsp+0x20]
  551e56:	mov    r13,QWORD PTR [r8]
  551e59:	sub    rdx,r13
  551e5c:	cmp    rsi,rdx
  551e5f:	jb     551ef0 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551e65:	mov    rdx,QWORD PTR [rsp+0x18]
  551e6a:	mov    r12,QWORD PTR [rdx]
  551e6d:	lea    rdx,[r13*2+0x0]
  551e75:	add    rdx,r13
  551e78:	add    rdx,r12
  551e7b:	add    rdx,rsi
  551e7e:	inc    rdx
  551e81:	mov    r8,QWORD PTR [rsp+0x10]
  551e86:	mov    r8,QWORD PTR [r8]
  551e89:	cmp    rdx,r8
  551e8c:	jbe    551ef0 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551e8e:	mov    rdx,QWORD PTR [rsp]
  551e92:	mov    r9,QWORD PTR [rdx+0x4008]
  551e99:	cmp    r9,0x155
  551ea0:	je     55203b <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551ea6:	jae    5520c1 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551eac:	lea    edx,[r13+r13*2+0x0]
  551eb1:	add    r12d,edx
  551eb4:	sub    r12d,r8d
  551eb7:	lea    edx,[rsi+r12*1]
  551ebb:	inc    edx
  551ebd:	mov    r8,QWORD PTR [rsp]
  551ec1:	mov    DWORD PTR [r8+r9*8+0x1ff8],r14d
  551ec9:	mov    DWORD PTR [r8+r9*8+0x1ffc],edx
  551ed1:	inc    QWORD PTR [r8+0x4008]
  551ed8:	mov    rdx,QWORD PTR [rsp+0x8]
  551edd:	mov    r9d,DWORD PTR [rdx+0x218]
  551ee4:	data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
  551ef0:	cmp    r11d,r9d
  551ef3:	jb     551f90 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551ef9:	mov    rdx,QWORD PTR [rsp+0x28]
  551efe:	mov    rdx,QWORD PTR [rdx]
  551f01:	mov    r8,QWORD PTR [rsp+0x20]
  551f06:	mov    r12,QWORD PTR [r8]
  551f09:	sub    rdx,r12
  551f0c:	cmp    rsi,rdx
  551f0f:	jb     551f90 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551f11:	mov    rdx,QWORD PTR [rsp+0x18]
  551f16:	mov    r13,QWORD PTR [rdx]
  551f19:	lea    rdx,[r12*4+0x0]
  551f21:	add    rdx,r13
  551f24:	add    rdx,rsi
  551f27:	inc    rdx
  551f2a:	mov    r8,QWORD PTR [rsp+0x10]
  551f2f:	mov    r8,QWORD PTR [r8]
  551f32:	cmp    rdx,r8
  551f35:	jbe    551f90 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551f37:	mov    rdx,QWORD PTR [rsp]
  551f3b:	mov    r9,QWORD PTR [rdx+0x4010]
  551f42:	cmp    r9,0x155
  551f49:	je     55203b <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551f4f:	jae    5520c1 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551f55:	lea    edx,[r13+r12*4+0x0]
  551f5a:	sub    edx,r8d
  551f5d:	add    edx,esi
  551f5f:	inc    edx
  551f61:	mov    r8,QWORD PTR [rsp]
  551f65:	mov    DWORD PTR [r8+r9*8+0x2aa0],r11d
  551f6d:	mov    DWORD PTR [r8+r9*8+0x2aa4],edx
  551f75:	inc    QWORD PTR [r8+0x4010]
  551f7c:	mov    rdx,QWORD PTR [rsp+0x8]
  551f81:	mov    r9d,DWORD PTR [rdx+0x218]
  551f88:	nop    DWORD PTR [rax+rax*1+0x0]
  551f90:	cmp    ecx,r9d
  551f93:	mov    r9,QWORD PTR [rsp+0x50]
  551f98:	jb     551be0 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551f9e:	mov    rdx,QWORD PTR [rsp+0x28]
  551fa3:	mov    rdx,QWORD PTR [rdx]
  551fa6:	mov    r8,QWORD PTR [rsp+0x20]
  551fab:	mov    r13,QWORD PTR [r8]
  551fae:	sub    rdx,r13
  551fb1:	cmp    rsi,rdx
  551fb4:	jb     551be0 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551fba:	mov    rdx,QWORD PTR [rsp+0x18]
  551fbf:	mov    r12,QWORD PTR [rdx]
  551fc2:	lea    rdx,[r13*4+0x0]
  551fca:	add    rdx,r13
  551fcd:	add    rdx,r12
  551fd0:	add    rdx,rsi
  551fd3:	inc    rdx
  551fd6:	mov    r8,QWORD PTR [rsp+0x10]
  551fdb:	mov    r8,QWORD PTR [r8]
  551fde:	cmp    rdx,r8
  551fe1:	jbe    551be0 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551fe7:	mov    rdx,QWORD PTR [rsp]
  551feb:	mov    r9,QWORD PTR [rdx+0x4018]
  551ff2:	cmp    r9,0x155
  551ff9:	je     55203b <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  551ffb:	jae    5520c1 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  552001:	lea    edx,[r13+r13*4+0x0]
  552006:	add    r12d,edx
  552009:	sub    r12d,r8d
  55200c:	lea    edx,[rsi+r12*1]
  552010:	inc    edx
  552012:	mov    r8,QWORD PTR [rsp]
  552016:	mov    DWORD PTR [r8+r9*8+0x3548],ecx
  55201e:	mov    DWORD PTR [r8+r9*8+0x354c],edx
  552026:	inc    QWORD PTR [r8+0x4018]
  55202d:	mov    r9,QWORD PTR [rsp+0x50]
  552032:	jmp    551be0 <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  552037:	xor    eax,eax
  552039:	jmp    55203d <_RINvNtNtCsbEHIfzOmSq4_10matcher_rs6search5
  55203b:	mov    al,0x1
  55203d:	add    rsp,0x68
  552041:	pop    rbx
  552042:	pop    r12
  552044:	pop    r13
  552046:	pop    r14
  552048:	pop    r15
  55204a:	pop    rbp
  55204b:	ret
  55204c:	lea    rcx,[rip+0x147965]        # 6999b8 <anon.ef50e4dc24
  552053:	xor    edi,edi
  552055:	mov    rsi,QWORD PTR [rsp+0x48]
  55205a:	mov    rdx,r9
  55205d:	call   QWORD PTR [rip+0x14e705]        # 6a0768 <_DYNAMIC+
  552063:	mov    rdi,rdx
  552066:	lea    rcx,[rip+0x147963]        # 6999d0 <anon.ef50e4dc24
  55206d:	mov    rsi,r9
  552070:	mov    rdx,r9
  552073:	call   QWORD PTR [rip+0x14e6ef]        # 6a0768 <_DYNAMIC+
  552079:	mov    rdi,QWORD PTR [rsp+0x38]
  55207e:	lea    rcx,[rip+0x14794b]        # 6999d0 <anon.ef50e4dc24
  552085:	mov    rsi,r9
  552088:	mov    rdx,r9
  55208b:	call   QWORD PTR [rip+0x14e6d7]        # 6a0768 <_DYNAMIC+
  552091:	mov    rdi,QWORD PTR [rsp+0x30]
  552096:	lea    rcx,[rip+0x147933]        # 6999d0 <anon.ef50e4dc24
  55209d:	mov    rsi,r9
  5520a0:	mov    rdx,r9
  5520a3:	call   QWORD PTR [rip+0x14e6bf]        # 6a0768 <_DYNAMIC+
  5520a9:	mov    rdi,QWORD PTR [rsp+0x40]
  5520ae:	lea    rcx,[rip+0x14791b]        # 6999d0 <anon.ef50e4dc24
  5520b5:	mov    rsi,r9
  5520b8:	mov    rdx,r9
  5520bb:	call   QWORD PTR [rip+0x14e6a7]        # 6a0768 <_DYNAMIC+
  5520c1:	lea    rdx,[rip+0x148a00]        # 69aac8 <anon.ef50e4dc24
  5520c8:	mov    esi,0x155
  5520cd:	mov    rdi,r9
  5520d0:	call   QWORD PTR [rip+0x14e65a]        # 6a0730 <_DYNAMIC+
