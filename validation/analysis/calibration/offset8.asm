sha256 16d224d07b600ec650ce5e798f72c5880f0032f0c42595c32e0d8f54abdcbc92
start 0x466240 size 368 <matcher_rs::search::xor::Rows>::walk::<true, false, (&matcher_rs::search::xor::Report, usize), <matcher_rs::search::xor::Rows>::first<true>::{closure#0}>
000 push   rbp
001 push   r15
003 push   r14
005 push   r12
007 push   rbx
008 xor    eax,eax
00a test   r8,r8
00d je     +141
013 lea    rbx,[rcx+r8*1]
017 mov    r14,QWORD PTR [rdi+0x8]
01b mov    r9,QWORD PTR [rdi+0x10]
01f xor    r10d,r10d
022 jmp    +03c
024 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
030 mov    r10d,r11d
033 cmp    rcx,rbx
036 je     +141
03c movzx  r11d,BYTE PTR [rcx]
040 test   r11b,r11b
043 js     +060
045 inc    rcx
048 mov    r15d,r11d
04b xor    r11d,r11d
04e cmp    rdx,r15
051 jbe    +030
053 jmp    +100
058 nop    DWORD PTR [rax+rax*1+0x0]
060 mov    ebp,r11d
063 and    ebp,0x1f
066 movzx  r12d,BYTE PTR [rcx+0x1]
06b and    r12d,0x3f
06f cmp    r11b,0xdf
073 jbe    +0b9
075 movzx  r15d,BYTE PTR [rcx+0x2]
07a shl    r12d,0x6
07e and    r15d,0x3f
082 or     r15d,r12d
085 cmp    r11b,0xf0
089 jb     +0d6
08b movzx  r11d,BYTE PTR [rcx+0x3]
090 add    rcx,0x4
094 and    ebp,0x7
097 shl    ebp,0x12
09a shl    r15d,0x6
09e and    r11d,0x3f
0a2 or     r11d,r15d
0a5 or     r11d,ebp
0a8 mov    r15d,r11d
0ab xor    r11d,r11d
0ae cmp    rdx,r15
0b1 jbe    +030
0b7 jmp    +100
0b9 add    rcx,0x2
0bd shl    ebp,0x6
0c0 or     ebp,r12d
0c3 mov    r11d,ebp
0c6 mov    r15d,r11d
0c9 xor    r11d,r11d
0cc cmp    rdx,r15
0cf ja     +100
0d1 jmp    +030
0d6 add    rcx,0x3
0da shl    ebp,0xc
0dd or     r15d,ebp
0e0 mov    r11d,r15d
0e3 mov    r15d,r11d
0e6 xor    r11d,r11d
0e9 cmp    rdx,r15
0ec jbe    +030
0f2 data16 data16 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
100 movzx  ebp,WORD PTR [rsi+r15*2]
105 test   ebp,ebp
107 je     +030
10d add    r10d,ebp
110 cmp    r9,r10
113 jbe    +14d
115 mov    r11d,DWORD PTR [r14+r10*4]
119 test   r11d,r11d
11c jns    +030
122 not    r11d
125 mov    rsi,QWORD PTR [rdi+0x28]
129 cmp    rsi,r11
12c jbe    +160
12e shl    r11,0x4
132 add    r11,QWORD PTR [rdi+0x20]
136 sub    r8,rbx
139 add    r8,rcx
13c mov    rax,r11
13f jmp    +141
141 mov    rdx,r8
144 pop    rbx
145 pop    r12
147 pop    r14
149 pop    r15
14b pop    rbp
14c ret
14d lea    rdx,[rip+0x2310b4]        # 697448
154 mov    rdi,r10
157 mov    rsi,r9
15a call   QWORD PTR [rip+0x23b0b0]        # 6a1450
160 lea    rdx,[rip+0x2310b9]        # 697460
167 mov    rdi,r11
16a call   QWORD PTR [rip+0x23b0a0]        # 6a1450
