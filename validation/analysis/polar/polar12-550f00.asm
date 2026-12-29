
/workspace/scratch/batchlab/profile-on-polar12:     file format elf64-x86-64


Disassembly of section .text:

0000000000550f00 :
  550f00:	push   rbp
  550f01:	push   r15
  550f03:	push   r14
  550f05:	push   r13
  550f07:	push   r12
  550f09:	push   rbx
  550f0a:	sub    rsp,0x58
  550f0e:	mov    r9,rdx
  550f11:	mov    QWORD PTR [rsp+0x50],rsi
  550f16:	xor    eax,eax
  550f18:	sub    rdx,rcx
  550f1b:	cmovae rax,rdx
  550f1f:	movabs rcx,0xaaaaaaaaaaaaaaab
  550f29:	mul    rcx
  550f2c:	shr    rdx,0x2
  550f30:	lea    rcx,[rdx+rdx*4]
  550f34:	mov    rax,r9
  550f37:	mov    QWORD PTR [rsp+0x40],rcx
  550f3c:	sub    rax,rcx
  550f3f:	mov    QWORD PTR [rsp+0x48],rax
  550f44:	cmp    rax,r9
  550f47:	ja     551410 
  550f4d:	lea    r14,[rdx+rdx*1]
  550f51:	cmp    r14,r9
  550f54:	ja     55143a 
  550f5a:	lea    rax,[rdx+rdx*2]
  550f5e:	mov    QWORD PTR [rsp+0x38],rax
  550f63:	cmp    rax,r9
  550f66:	ja     551427 
  550f6c:	lea    rax,[rdx*4+0x0]
  550f74:	mov    QWORD PTR [rsp+0x30],rax
  550f79:	cmp    rax,r9
  550f7c:	ja     55142e 
  550f82:	lea    rax,[rdx+rdx*4]
  550f86:	cmp    rax,r9
  550f89:	ja     551435 
  550f8f:	xor    eax,eax
  550f91:	cmp    QWORD PTR [rsp+0x48],0x0
  550f97:	je     5513fd 
  550f9d:	mov    rcx,QWORD PTR [rsp+0x50]
  550fa2:	add    QWORD PTR [rsp+0x30],rcx
  550fa7:	add    QWORD PTR [rsp+0x38],rcx
  550fac:	add    r14,rcx
  550faf:	add    rdx,rcx
  550fb2:	add    QWORD PTR [rsp+0x40],rcx
  550fb7:	mov    rcx,QWORD PTR [r8+0x8]
  550fbb:	mov    QWORD PTR [rsp+0x28],rcx
  550fc0:	mov    rcx,QWORD PTR [r8+0x10]
  550fc4:	mov    QWORD PTR [rsp+0x20],rcx
  550fc9:	mov    rcx,QWORD PTR [r8+0x18]
  550fcd:	mov    QWORD PTR [rsp+0x18],rcx
  550fd2:	mov    rcx,QWORD PTR [r8+0x20]
  550fd6:	mov    QWORD PTR [rsp+0x10],rcx
  550fdb:	mov    rcx,QWORD PTR [r8+0x28]
  550fdf:	mov    QWORD PTR [rsp+0x8],rcx
  550fe4:	mov    r13,QWORD PTR [rdi+0x210]
  550feb:	mov    ecx,DWORD PTR [rdi+0x218]
  550ff1:	sub    r13,rcx
  550ff4:	shl    r13,0x2
  550ff8:	add    r13,QWORD PTR [rdi+0x208]
  550fff:	xor    ebp,ebp
  551001:	xor    r15d,r15d
  551004:	xor    r12d,r12d
  551007:	xor    r10d,r10d
  55100a:	xor    ebx,ebx
  55100c:	xor    r8d,r8d
  55100f:	jmp    551051 
  551011:	lea    r14d,[r14+r14*4]
  551015:	add    esi,r14d
  551018:	sub    esi,ecx
  55101a:	lea    ecx,[r8+rsi*1]
  55101e:	inc    ecx
  551020:	mov    rsi,QWORD PTR [rsp+0x8]
  551025:	mov    DWORD PTR [rsi+r9*8+0x3548],ebx
  55102d:	mov    DWORD PTR [rsi+r9*8+0x354c],ecx
  551035:	inc    QWORD PTR [rsi+0x4018]
  55103c:	nop    DWORD PTR [rax+0x0]
  551040:	inc    r8
  551043:	cmp    QWORD PTR [rsp+0x48],r8
  551048:	mov    r14,r11
  55104b:	je     5513fb 
  551051:	mov    rcx,QWORD PTR [rsp+0x50]
  551056:	movzx  ecx,BYTE PTR [rcx+r8*1]
  55105b:	movzx  ecx,WORD PTR [rdi+rcx*2]
  55105f:	movsxd rsi,ebp
  551062:	add    rcx,r13
  551065:	mov    ebp,DWORD PTR [rcx+rsi*4]
  551068:	movzx  ecx,BYTE PTR [rdx+r8*1]
  55106d:	movzx  ecx,WORD PTR [rdi+rcx*2]
  551071:	cdqe
  551073:	add    rcx,r13
  551076:	mov    eax,DWORD PTR [rcx+rax*4]
  551079:	mov    r11,r14
  55107c:	movzx  ecx,BYTE PTR [r14+r8*1]
  551081:	movzx  ecx,WORD PTR [rdi+rcx*2]
  551085:	movsxd rsi,r15d
  551088:	add    rcx,r13
  55108b:	mov    r15d,DWORD PTR [rcx+rsi*4]
  55108f:	mov    rcx,QWORD PTR [rsp+0x38]
  551094:	movzx  ecx,BYTE PTR [rcx+r8*1]
  551099:	movzx  ecx,WORD PTR [rdi+rcx*2]
  55109d:	movsxd rsi,r12d
  5510a0:	add    rcx,r13
  5510a3:	mov    r12d,DWORD PTR [rcx+rsi*4]
  5510a7:	mov    rcx,QWORD PTR [rsp+0x30]
  5510ac:	movzx  ecx,BYTE PTR [rcx+r8*1]
  5510b1:	movzx  ecx,WORD PTR [rdi+rcx*2]
  5510b5:	movsxd rsi,r10d
  5510b8:	add    rcx,r13
  5510bb:	mov    r10d,DWORD PTR [rcx+rsi*4]
  5510bf:	mov    ecx,eax
  5510c1:	or     ecx,ebp
  5510c3:	mov    esi,r15d
  5510c6:	or     esi,r12d
  5510c9:	or     esi,ecx
  5510cb:	mov    rcx,QWORD PTR [rsp+0x40]
  5510d0:	movzx  ecx,BYTE PTR [rcx+r8*1]
  5510d5:	movzx  ecx,WORD PTR [rdi+rcx*2]
  5510d9:	movsxd r9,ebx
  5510dc:	add    rcx,r13
  5510df:	mov    ebx,DWORD PTR [rcx+r9*4]
  5510e3:	or     esi,r10d
  5510e6:	or     esi,ebx
  5510e8:	jns    551040 
  5510ee:	test   ebp,ebp
  5510f0:	jns    551150 
  5510f2:	mov    rcx,QWORD PTR [rsp+0x18]
  5510f7:	mov    rsi,QWORD PTR [rcx]
  5510fa:	lea    r9,[r8+rsi*1]
  5510fe:	inc    r9
  551101:	mov    rcx,QWORD PTR [rsp+0x10]
  551106:	mov    rcx,QWORD PTR [rcx]
  551109:	cmp    r9,rcx
  55110c:	jbe    551150 
  55110e:	mov    r9,QWORD PTR [rsp+0x8]
  551113:	mov    r9,QWORD PTR [r9+0x3ff0]
  55111a:	cmp    r9,0x155
  551121:	je     55140c 
  551127:	jae    5513e6 
  55112d:	sub    esi,ecx
  55112f:	lea    ecx,[r8+rsi*1]
  551133:	inc    ecx
  551135:	mov    rsi,QWORD PTR [rsp+0x8]
  55113a:	mov    DWORD PTR [rsi+r9*8],ebp
  55113e:	mov    DWORD PTR [rsi+r9*8+0x4],ecx
  551143:	inc    QWORD PTR [rsi+0x3ff0]
  55114a:	nop    WORD PTR [rax+rax*1+0x0]
  551150:	test   eax,eax
  551152:	jns    5511d0 
  551154:	mov    rcx,QWORD PTR [rsp+0x28]
  551159:	mov    rcx,QWORD PTR [rcx]
  55115c:	mov    rsi,QWORD PTR [rsp+0x20]
  551161:	mov    rsi,QWORD PTR [rsi]
  551164:	sub    rcx,rsi
  551167:	cmp    r8,rcx
  55116a:	jb     5511d0 
  55116c:	mov    rcx,QWORD PTR [rsp+0x18]
  551171:	add    rsi,QWORD PTR [rcx]
  551174:	lea    r9,[r8+rsi*1]
  551178:	inc    r9
  55117b:	mov    rcx,QWORD PTR [rsp+0x10]
  551180:	mov    rcx,QWORD PTR [rcx]
  551183:	cmp    r9,rcx
  551186:	jbe    5511d0 
  551188:	mov    r9,QWORD PTR [rsp+0x8]
  55118d:	mov    r9,QWORD PTR [r9+0x3ff8]
  551194:	cmp    r9,0x155
  55119b:	je     55140c 
  5511a1:	jae    5513e6 
  5511a7:	sub    rsi,rcx
  5511aa:	lea    rcx,[r8+rsi*1]
  5511ae:	inc    rcx
  5511b1:	mov    rsi,QWORD PTR [rsp+0x8]
  5511b6:	mov    DWORD PTR [rsi+r9*8+0xaa8],eax
  5511be:	mov    DWORD PTR [rsi+r9*8+0xaac],ecx
  5511c6:	inc    QWORD PTR [rsi+0x3ff8]
  5511cd:	nop    DWORD PTR [rax]
  5511d0:	test   r15d,r15d
  5511d3:	jns    551260 
  5511d9:	mov    rcx,QWORD PTR [rsp+0x28]
  5511de:	mov    rcx,QWORD PTR [rcx]
  5511e1:	mov    rsi,QWORD PTR [rsp+0x20]
  5511e6:	mov    rsi,QWORD PTR [rsi]
  5511e9:	sub    rcx,rsi
  5511ec:	cmp    r8,rcx
  5511ef:	jb     551260 
  5511f1:	mov    rcx,QWORD PTR [rsp+0x18]
  5511f6:	mov    r14,QWORD PTR [rcx]
  5511f9:	lea    rcx,[r14+rsi*2]
  5511fd:	lea    r9,[r8+rcx*1]
  551201:	inc    r9
  551204:	mov    rcx,QWORD PTR [rsp+0x10]
  551209:	mov    rcx,QWORD PTR [rcx]
  55120c:	cmp    r9,rcx
  55120f:	jbe    551260 
  551211:	mov    r9,QWORD PTR [rsp+0x8]
  551216:	mov    r9,QWORD PTR [r9+0x4000]
  55121d:	cmp    r9,0x155
  551224:	je     55140c 
  55122a:	jae    5513e6 
  551230:	lea    esi,[r14+rsi*2]
  551234:	sub    esi,ecx
  551236:	lea    ecx,[r8+rsi*1]
  55123a:	inc    ecx
  55123c:	mov    rsi,QWORD PTR [rsp+0x8]
  551241:	mov    DWORD PTR [rsi+r9*8+0x1550],r15d
  551249:	mov    DWORD PTR [rsi+r9*8+0x1554],ecx
  551251:	inc    QWORD PTR [rsi+0x4000]
  551258:	nop    DWORD PTR [rax+rax*1+0x0]
  551260:	test   r12d,r12d
  551263:	jns    5512f0 
  551269:	mov    rcx,QWORD PTR [rsp+0x28]
  55126e:	mov    rcx,QWORD PTR [rcx]
  551271:	mov    rsi,QWORD PTR [rsp+0x20]
  551276:	mov    r14,QWORD PTR [rsi]
  551279:	sub    rcx,r14
  55127c:	cmp    r8,rcx
  55127f:	jb     5512f0 
  551281:	mov    rcx,QWORD PTR [rsp+0x18]
  551286:	mov    rsi,QWORD PTR [rcx]
  551289:	lea    rcx,[r14+r14*2]
  55128d:	add    rcx,rsi
  551290:	lea    r9,[r8+rcx*1]
  551294:	inc    r9
  551297:	mov    rcx,QWORD PTR [rsp+0x10]
  55129c:	mov    rcx,QWORD PTR [rcx]
  55129f:	cmp    r9,rcx
  5512a2:	jbe    5512f0 
  5512a4:	mov    r9,QWORD PTR [rsp+0x8]
  5512a9:	mov    r9,QWORD PTR [r9+0x4008]
  5512b0:	cmp    r9,0x155
  5512b7:	je     55140c 
  5512bd:	jae    5513e6 
  5512c3:	lea    r14d,[r14+r14*2]
  5512c7:	add    esi,r14d
  5512ca:	sub    esi,ecx
  5512cc:	lea    ecx,[r8+rsi*1]
  5512d0:	inc    ecx
  5512d2:	mov    rsi,QWORD PTR [rsp+0x8]
  5512d7:	mov    DWORD PTR [rsi+r9*8+0x1ff8],r12d
  5512df:	mov    DWORD PTR [rsi+r9*8+0x1ffc],ecx
  5512e7:	inc    QWORD PTR [rsi+0x4008]
  5512ee:	xchg   ax,ax
  5512f0:	test   r10d,r10d
  5512f3:	jns    551380 
  5512f9:	mov    rcx,QWORD PTR [rsp+0x28]
  5512fe:	mov    rcx,QWORD PTR [rcx]
  551301:	mov    rsi,QWORD PTR [rsp+0x20]
  551306:	mov    rsi,QWORD PTR [rsi]
  551309:	sub    rcx,rsi
  55130c:	cmp    r8,rcx
  55130f:	jb     551380 
  551311:	mov    rcx,QWORD PTR [rsp+0x18]
  551316:	mov    r14,QWORD PTR [rcx]
  551319:	lea    rcx,[r14+rsi*4]
  55131d:	lea    r9,[r8+rcx*1]
  551321:	inc    r9
  551324:	mov    rcx,QWORD PTR [rsp+0x10]
  551329:	mov    rcx,QWORD PTR [rcx]
  55132c:	cmp    r9,rcx
  55132f:	jbe    551380 
  551331:	mov    r9,QWORD PTR [rsp+0x8]
  551336:	mov    r9,QWORD PTR [r9+0x4010]
  55133d:	cmp    r9,0x155
  551344:	je     55140c 
  55134a:	jae    5513e6 
  551350:	lea    esi,[r14+rsi*4]
  551354:	sub    esi,ecx
  551356:	lea    ecx,[r8+rsi*1]
  55135a:	inc    ecx
  55135c:	mov    rsi,QWORD PTR [rsp+0x8]
  551361:	mov    DWORD PTR [rsi+r9*8+0x2aa0],r10d
  551369:	mov    DWORD PTR [rsi+r9*8+0x2aa4],ecx
  551371:	inc    QWORD PTR [rsi+0x4010]
  551378:	nop    DWORD PTR [rax+rax*1+0x0]
  551380:	test   ebx,ebx
  551382:	jns    551040 
  551388:	mov    rcx,QWORD PTR [rsp+0x28]
  55138d:	mov    rcx,QWORD PTR [rcx]
  551390:	mov    rsi,QWORD PTR [rsp+0x20]
  551395:	mov    r14,QWORD PTR [rsi]
  551398:	sub    rcx,r14
  55139b:	cmp    r8,rcx
  55139e:	jb     551040 
  5513a4:	mov    rcx,QWORD PTR [rsp+0x18]
  5513a9:	mov    rsi,QWORD PTR [rcx]
  5513ac:	lea    rcx,[r14+r14*4]
  5513b0:	add    rcx,rsi
  5513b3:	lea    r9,[r8+rcx*1]
  5513b7:	inc    r9
  5513ba:	mov    rcx,QWORD PTR [rsp+0x10]
  5513bf:	mov    rcx,QWORD PTR [rcx]
  5513c2:	cmp    r9,rcx
  5513c5:	jbe    551040 
  5513cb:	mov    r9,QWORD PTR [rsp+0x8]
  5513d0:	mov    r9,QWORD PTR [r9+0x4018]
  5513d7:	cmp    r9,0x155
  5513de:	je     55140c 
  5513e0:	jb     551011 
  5513e6:	lea    rdx,[rip+0x148b6b]        # 699f58 
  5513ed:	mov    esi,0x155
  5513f2:	mov    rdi,r9
  5513f5:	call   QWORD PTR [rip+0x14e80d]        # 69fc08 
  5513fb:	xor    eax,eax
  5513fd:	add    rsp,0x58
  551401:	pop    rbx
  551402:	pop    r12
  551404:	pop    r13
  551406:	pop    r14
  551408:	pop    r15
  55140a:	pop    rbp
  55140b:	ret
  55140c:	mov    al,0x1
  55140e:	jmp    5513fd 
  551410:	lea    rcx,[rip+0x147a19]        # 698e30 
  551417:	xor    edi,edi
  551419:	mov    rsi,QWORD PTR [rsp+0x48]
  55141e:	mov    rdx,r9
  551421:	call   QWORD PTR [rip+0x14e819]        # 69fc40 
  551427:	mov    r14,QWORD PTR [rsp+0x38]
  55142c:	jmp    55143a 
  55142e:	mov    r14,QWORD PTR [rsp+0x30]
  551433:	jmp    55143a 
  551435:	mov    r14,QWORD PTR [rsp+0x40]
  55143a:	lea    rcx,[rip+0x147a07]        # 698e48 
  551441:	mov    rdi,r14
  551444:	mov    rsi,r9
  551447:	mov    rdx,r9
  55144a:	call   QWORD PTR [rip+0x14e7f0]        # 69fc40 
