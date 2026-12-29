sha256 121162484b9d8d9217f37b2445cb5e6dcf2a10895bfba11bcc8e41c5894f746d
start 0x4662d0 size 387 <matcher_rs::search::xor::Rows>::walk::<true, false, (&matcher_rs::search::xor::Report, usize), <matcher_rs::search::xor::Rows>::first<true>::{closure#0}>
000 push   rbp
001 push   r15
003 push   r14
005 push   r12
007 push   rbx
008 test   r8,r8
00b je     +155
011 add    r8,rcx
014 mov    rbx,QWORD PTR [rdi+0x8]
018 mov    r10,QWORD PTR [rdi+0x10]
01c xor    r9d,r9d
01f xor    r11d,r11d
022 jmp    +042
024 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
030 sub    r11,r14
033 add    r11,rcx
036 mov    r9d,eax
039 cmp    rcx,r8
03c je     +155
042 mov    r14,rcx
045 movzx  eax,BYTE PTR [rcx]
048 test   al,al
04a js     +060
04c lea    rcx,[r14+0x1]
050 mov    r15d,eax
053 xor    eax,eax
055 cmp    rdx,r15
058 jbe    +030
05a jmp    +0f0
05f nop
060 mov    ebp,eax
062 and    ebp,0x1f
065 movzx  r12d,BYTE PTR [r14+0x1]
06a and    r12d,0x3f
06e cmp    al,0xdf
070 jbe    +0ad
072 movzx  r15d,BYTE PTR [r14+0x2]
077 shl    r12d,0x6
07b and    r15d,0x3f
07f or     r15d,r12d
082 cmp    al,0xf0
084 jb     +0c9
086 lea    rcx,[r14+0x4]
08a movzx  eax,BYTE PTR [r14+0x3]
08f and    ebp,0x7
092 shl    ebp,0x12
095 shl    r15d,0x6
099 and    eax,0x3f
09c or     eax,r15d
09f or     eax,ebp
0a1 mov    r15d,eax
0a4 xor    eax,eax
0a6 cmp    rdx,r15
0a9 jbe    +030
0ab jmp    +0f0
0ad lea    rcx,[r14+0x2]
0b1 shl    ebp,0x6
0b4 or     ebp,r12d
0b7 mov    eax,ebp
0b9 mov    r15d,eax
0bc xor    eax,eax
0be cmp    rdx,r15
0c1 jbe    +030
0c7 jmp    +0f0
0c9 lea    rcx,[r14+0x3]
0cd shl    ebp,0xc
0d0 or     r15d,ebp
0d3 mov    eax,r15d
0d6 mov    r15d,eax
0d9 xor    eax,eax
0db cmp    rdx,r15
0de jbe    +030
0e4 data16 data16 cs nop WORD PTR [rax+rax*1+0x0]
0f0 movzx  ebp,WORD PTR [rsi+r15*2]
0f5 test   ebp,ebp
0f7 je     +030
0fd add    r9d,ebp
100 cmp    r10,r9
103 jbe    +160
105 mov    eax,DWORD PTR [rbx+r9*4]
109 test   eax,eax
10b jns    +030
111 not    eax
113 mov    rsi,QWORD PTR [rdi+0x28]
117 cmp    rsi,rax
11a jbe    +173
11c shl    rax,0x4
120 mov    edx,0x1
125 cmp    r15d,0x80
12c jb     +14c
12e mov    edx,0x2
133 cmp    r15d,0x800
13a jb     +14c
13c cmp    r15d,0x10000
143 mov    edx,0x4
148 sbb    rdx,0x0
14c add    rax,QWORD PTR [rdi+0x20]
150 add    rdx,r11
153 jmp    +157
155 xor    eax,eax
157 pop    rbx
158 pop    r12
15a pop    r14
15c pop    r15
15e pop    rbp
15f ret
160 lea    rdx,[rip+0x2319b1]        # 697de8
167 mov    rdi,r9
16a mov    rsi,r10
16d call   QWORD PTR [rip+0x23b9ad]        # 6a1df0
173 lea    rdx,[rip+0x2319b6]        # 697e00
17a mov    rdi,rax
17d call   QWORD PTR [rip+0x23b99d]        # 6a1df0
