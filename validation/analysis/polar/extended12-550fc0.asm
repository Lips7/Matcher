
/workspace/scratch/batchlab/profile-on-extended12:     file format elf64-x86-64


Disassembly of section .text:

0000000000550fc0 :
  550fc0:	push   rbp
  550fc1:	push   r15
  550fc3:	push   r14
  550fc5:	push   r13
  550fc7:	push   r12
  550fc9:	push   rbx
  550fca:	sub    rsp,0x58
  550fce:	mov    r9,rdx
  550fd1:	mov    QWORD PTR [rsp+0x50],rsi
  550fd6:	xor    eax,eax
  550fd8:	sub    rdx,rcx
  550fdb:	cmovae rax,rdx
  550fdf:	movabs rcx,0xaaaaaaaaaaaaaaab
  550fe9:	mul    rcx
  550fec:	shr    rdx,0x2
  550ff0:	lea    rcx,[rdx+rdx*4]
  550ff4:	mov    rax,r9
  550ff7:	mov    QWORD PTR [rsp+0x40],rcx
  550ffc:	sub    rax,rcx
  550fff:	mov    QWORD PTR [rsp+0x48],rax
  551004:	cmp    rax,r9
  551007:	ja     5514d1 
  55100d:	lea    rsi,[rdx+rdx*1]
  551011:	cmp    rsi,r9
  551014:	ja     5514fb 
  55101a:	lea    rax,[rdx+rdx*2]
  55101e:	mov    QWORD PTR [rsp+0x38],rax
  551023:	cmp    rax,r9
  551026:	ja     5514e8 
  55102c:	lea    rax,[rdx*4+0x0]
  551034:	mov    QWORD PTR [rsp+0x30],rax
  551039:	cmp    rax,r9
  55103c:	ja     5514ef 
  551042:	lea    rax,[rdx+rdx*4]
  551046:	cmp    rax,r9
  551049:	ja     5514f6 
  55104f:	cmp    QWORD PTR [rsp+0x48],0x0
  551055:	je     5514bc 
  55105b:	mov    rax,QWORD PTR [rsp+0x50]
  551060:	add    QWORD PTR [rsp+0x30],rax
  551065:	add    QWORD PTR [rsp+0x38],rax
  55106a:	add    rsi,rax
  55106d:	add    rdx,rax
  551070:	add    QWORD PTR [rsp+0x40],rax
  551075:	mov    rax,QWORD PTR [r8+0x8]
  551079:	mov    QWORD PTR [rsp+0x28],rax
  55107e:	mov    rax,QWORD PTR [r8+0x10]
  551082:	mov    QWORD PTR [rsp+0x20],rax
  551087:	mov    rax,QWORD PTR [r8+0x18]
  55108b:	mov    QWORD PTR [rsp+0x18],rax
  551090:	mov    rax,QWORD PTR [r8+0x20]
  551094:	mov    QWORD PTR [rsp+0x10],rax
  551099:	mov    r13,QWORD PTR [rdi+0x210]
  5510a0:	mov    eax,DWORD PTR [rdi+0x218]
  5510a6:	sub    r13,rax
  5510a9:	shl    r13,0x2
  5510ad:	add    r13,QWORD PTR [rdi+0x208]
  5510b4:	mov    rax,QWORD PTR [r8+0x28]
  5510b8:	mov    QWORD PTR [rsp+0x8],rax
  5510bd:	xor    r12d,r12d
  5510c0:	xor    r9d,r9d
  5510c3:	xor    r14d,r14d
  5510c6:	xor    ebp,ebp
  5510c8:	xor    eax,eax
  5510ca:	xor    r8d,r8d
  5510cd:	xor    r15d,r15d
  5510d0:	jmp    551122 
  5510d2:	lea    ebx,[rbx+rbx*4]
  5510d5:	add    esi,ebx
  5510d7:	sub    esi,ecx
  5510d9:	lea    ecx,[r15+rsi*1]
  5510dd:	inc    ecx
  5510df:	mov    rsi,QWORD PTR [rsp+0x8]
  5510e4:	mov    DWORD PTR [rsi+r8*8+0x3548],r11d
  5510ec:	mov    DWORD PTR [rsi+r8*8+0x354c],ecx
  5510f4:	inc    QWORD PTR [rsi+0x4018]
  5510fb:	nop    DWORD PTR [rax+rax*1+0x0]
  551100:	inc    r15
  551103:	movsxd r12,r12d
  551106:	movsxd r9,r9d
  551109:	movsxd r14,r14d
  55110c:	movsxd rbp,ebp
  55110f:	cdqe
  551111:	movsxd r8,r11d
  551114:	cmp    QWORD PTR [rsp+0x48],r15
  551119:	mov    rsi,r10
  55111c:	je     5514bc 
  551122:	mov    rcx,QWORD PTR [rsp+0x50]
  551127:	movzx  ecx,BYTE PTR [rcx+r15*1]
  55112c:	movzx  ecx,WORD PTR [rdi+rcx*2]
  551130:	add    rcx,r13
  551133:	mov    r12d,DWORD PTR [rcx+r12*4]
  551137:	movzx  ecx,BYTE PTR [rdx+r15*1]
  55113c:	movzx  ecx,WORD PTR [rdi+rcx*2]
  551140:	add    rcx,r13
  551143:	mov    r9d,DWORD PTR [rcx+r9*4]
  551147:	mov    r10,rsi
  55114a:	movzx  ecx,BYTE PTR [rsi+r15*1]
  55114f:	movzx  ecx,WORD PTR [rdi+rcx*2]
  551153:	add    rcx,r13
  551156:	mov    r14d,DWORD PTR [rcx+r14*4]
  55115a:	mov    rcx,QWORD PTR [rsp+0x38]
  55115f:	movzx  ecx,BYTE PTR [rcx+r15*1]
  551164:	movzx  ecx,WORD PTR [rdi+rcx*2]
  551168:	add    rcx,r13
  55116b:	mov    ebp,DWORD PTR [rcx+rbp*4]
  55116e:	mov    rcx,QWORD PTR [rsp+0x30]
  551173:	movzx  ecx,BYTE PTR [rcx+r15*1]
  551178:	movzx  ecx,WORD PTR [rdi+rcx*2]
  55117c:	add    rcx,r13
  55117f:	mov    eax,DWORD PTR [rcx+rax*4]
  551182:	mov    ecx,r9d
  551185:	or     ecx,r12d
  551188:	mov    esi,r14d
  55118b:	or     esi,ebp
  55118d:	or     esi,ecx
  55118f:	mov    rcx,QWORD PTR [rsp+0x40]
  551194:	movzx  ecx,BYTE PTR [rcx+r15*1]
  551199:	movzx  ecx,WORD PTR [rdi+rcx*2]
  55119d:	add    rcx,r13
  5511a0:	mov    r11d,DWORD PTR [rcx+r8*4]
  5511a4:	or     esi,eax
  5511a6:	or     esi,r11d
  5511a9:	jns    551100 
  5511af:	test   r12d,r12d
  5511b2:	jns    551210 
  5511b4:	mov    rcx,QWORD PTR [rsp+0x18]
  5511b9:	mov    rsi,QWORD PTR [rcx]
  5511bc:	lea    r8,[r15+rsi*1]
  5511c0:	inc    r8
  5511c3:	mov    rcx,QWORD PTR [rsp+0x10]
  5511c8:	mov    rcx,QWORD PTR [rcx]
  5511cb:	cmp    r8,rcx
  5511ce:	jbe    551210 
  5511d0:	mov    r8,QWORD PTR [rsp+0x8]
  5511d5:	mov    r8,QWORD PTR [r8+0x3ff0]
  5511dc:	cmp    r8,0x155
  5511e3:	je     5514cd 
  5511e9:	jae    5514a7 
  5511ef:	sub    esi,ecx
  5511f1:	lea    ecx,[r15+rsi*1]
  5511f5:	inc    ecx
  5511f7:	mov    rsi,QWORD PTR [rsp+0x8]
  5511fc:	mov    DWORD PTR [rsi+r8*8],r12d
  551200:	mov    DWORD PTR [rsi+r8*8+0x4],ecx
  551205:	inc    QWORD PTR [rsi+0x3ff0]
  55120c:	nop    DWORD PTR [rax+0x0]
  551210:	test   r9d,r9d
  551213:	jns    551290 
  551215:	mov    rcx,QWORD PTR [rsp+0x28]
  55121a:	mov    rcx,QWORD PTR [rcx]
  55121d:	mov    rsi,QWORD PTR [rsp+0x20]
  551222:	mov    rsi,QWORD PTR [rsi]
  551225:	sub    rcx,rsi
  551228:	cmp    r15,rcx
  55122b:	jb     551290 
  55122d:	mov    rcx,QWORD PTR [rsp+0x18]
  551232:	add    rsi,QWORD PTR [rcx]
  551235:	lea    r8,[r15+rsi*1]
  551239:	inc    r8
  55123c:	mov    rcx,QWORD PTR [rsp+0x10]
  551241:	mov    rcx,QWORD PTR [rcx]
  551244:	cmp    r8,rcx
  551247:	jbe    551290 
  551249:	mov    r8,QWORD PTR [rsp+0x8]
  55124e:	mov    r8,QWORD PTR [r8+0x3ff8]
  551255:	cmp    r8,0x155
  55125c:	je     5514cd 
  551262:	jae    5514a7 
  551268:	sub    rsi,rcx
  55126b:	lea    rcx,[r15+rsi*1]
  55126f:	inc    rcx
  551272:	mov    rsi,QWORD PTR [rsp+0x8]
  551277:	mov    DWORD PTR [rsi+r8*8+0xaa8],r9d
  55127f:	mov    DWORD PTR [rsi+r8*8+0xaac],ecx
  551287:	inc    QWORD PTR [rsi+0x3ff8]
  55128e:	xchg   ax,ax
  551290:	test   r14d,r14d
  551293:	jns    551320 
  551299:	mov    rcx,QWORD PTR [rsp+0x28]
  55129e:	mov    rcx,QWORD PTR [rcx]
  5512a1:	mov    rsi,QWORD PTR [rsp+0x20]
  5512a6:	mov    rsi,QWORD PTR [rsi]
  5512a9:	sub    rcx,rsi
  5512ac:	cmp    r15,rcx
  5512af:	jb     551320 
  5512b1:	mov    rcx,QWORD PTR [rsp+0x18]
  5512b6:	mov    rbx,QWORD PTR [rcx]
  5512b9:	lea    rcx,[rbx+rsi*2]
  5512bd:	lea    r8,[r15+rcx*1]
  5512c1:	inc    r8
  5512c4:	mov    rcx,QWORD PTR [rsp+0x10]
  5512c9:	mov    rcx,QWORD PTR [rcx]
  5512cc:	cmp    r8,rcx
  5512cf:	jbe    551320 
  5512d1:	mov    r8,QWORD PTR [rsp+0x8]
  5512d6:	mov    r8,QWORD PTR [r8+0x4000]
  5512dd:	cmp    r8,0x155
  5512e4:	je     5514cd 
  5512ea:	jae    5514a7 
  5512f0:	lea    esi,[rbx+rsi*2]
  5512f3:	sub    esi,ecx
  5512f5:	lea    ecx,[r15+rsi*1]
  5512f9:	inc    ecx
  5512fb:	mov    rsi,QWORD PTR [rsp+0x8]
  551300:	mov    DWORD PTR [rsi+r8*8+0x1550],r14d
  551308:	mov    DWORD PTR [rsi+r8*8+0x1554],ecx
  551310:	inc    QWORD PTR [rsi+0x4000]
  551317:	nop    WORD PTR [rax+rax*1+0x0]
  551320:	test   ebp,ebp
  551322:	jns    5513b0 
  551328:	mov    rcx,QWORD PTR [rsp+0x28]
  55132d:	mov    rcx,QWORD PTR [rcx]
  551330:	mov    rsi,QWORD PTR [rsp+0x20]
  551335:	mov    rbx,QWORD PTR [rsi]
  551338:	sub    rcx,rbx
  55133b:	cmp    r15,rcx
  55133e:	jb     5513b0 
  551340:	mov    rcx,QWORD PTR [rsp+0x18]
  551345:	mov    rsi,QWORD PTR [rcx]
  551348:	lea    rcx,[rbx+rbx*2]
  55134c:	add    rcx,rsi
  55134f:	lea    r8,[r15+rcx*1]
  551353:	inc    r8
  551356:	mov    rcx,QWORD PTR [rsp+0x10]
  55135b:	mov    rcx,QWORD PTR [rcx]
  55135e:	cmp    r8,rcx
  551361:	jbe    5513b0 
  551363:	mov    r8,QWORD PTR [rsp+0x8]
  551368:	mov    r8,QWORD PTR [r8+0x4008]
  55136f:	cmp    r8,0x155
  551376:	je     5514cd 
  55137c:	jae    5514a7 
  551382:	lea    ebx,[rbx+rbx*2]
  551385:	add    esi,ebx
  551387:	sub    esi,ecx
  551389:	lea    ecx,[r15+rsi*1]
  55138d:	inc    ecx
  55138f:	mov    rsi,QWORD PTR [rsp+0x8]
  551394:	mov    DWORD PTR [rsi+r8*8+0x1ff8],ebp
  55139c:	mov    DWORD PTR [rsi+r8*8+0x1ffc],ecx
  5513a4:	inc    QWORD PTR [rsi+0x4008]
  5513ab:	nop    DWORD PTR [rax+rax*1+0x0]
  5513b0:	test   eax,eax
  5513b2:	jns    551440 
  5513b8:	mov    rcx,QWORD PTR [rsp+0x28]
  5513bd:	mov    rcx,QWORD PTR [rcx]
  5513c0:	mov    rsi,QWORD PTR [rsp+0x20]
  5513c5:	mov    rsi,QWORD PTR [rsi]
  5513c8:	sub    rcx,rsi
  5513cb:	cmp    r15,rcx
  5513ce:	jb     551440 
  5513d0:	mov    rcx,QWORD PTR [rsp+0x18]
  5513d5:	mov    rbx,QWORD PTR [rcx]
  5513d8:	lea    rcx,[rbx+rsi*4]
  5513dc:	lea    r8,[r15+rcx*1]
  5513e0:	inc    r8
  5513e3:	mov    rcx,QWORD PTR [rsp+0x10]
  5513e8:	mov    rcx,QWORD PTR [rcx]
  5513eb:	cmp    r8,rcx
  5513ee:	jbe    551440 
  5513f0:	mov    r8,QWORD PTR [rsp+0x8]
  5513f5:	mov    r8,QWORD PTR [r8+0x4010]
  5513fc:	cmp    r8,0x155
  551403:	je     5514cd 
  551409:	jae    5514a7 
  55140f:	lea    esi,[rbx+rsi*4]
  551412:	sub    esi,ecx
  551414:	lea    ecx,[r15+rsi*1]
  551418:	inc    ecx
  55141a:	mov    rsi,QWORD PTR [rsp+0x8]
  55141f:	mov    DWORD PTR [rsi+r8*8+0x2aa0],eax
  551427:	mov    DWORD PTR [rsi+r8*8+0x2aa4],ecx
  55142f:	inc    QWORD PTR [rsi+0x4010]
  551436:	cs nop WORD PTR [rax+rax*1+0x0]
  551440:	test   r11d,r11d
  551443:	jns    551100 
  551449:	mov    rcx,QWORD PTR [rsp+0x28]
  55144e:	mov    rcx,QWORD PTR [rcx]
  551451:	mov    rsi,QWORD PTR [rsp+0x20]
  551456:	mov    rbx,QWORD PTR [rsi]
  551459:	sub    rcx,rbx
  55145c:	cmp    r15,rcx
  55145f:	jb     551100 
  551465:	mov    rcx,QWORD PTR [rsp+0x18]
  55146a:	mov    rsi,QWORD PTR [rcx]
  55146d:	lea    rcx,[rbx+rbx*4]
  551471:	add    rcx,rsi
  551474:	lea    r8,[r15+rcx*1]
  551478:	inc    r8
  55147b:	mov    rcx,QWORD PTR [rsp+0x10]
  551480:	mov    rcx,QWORD PTR [rcx]
  551483:	cmp    r8,rcx
  551486:	jbe    551100 
  55148c:	mov    r8,QWORD PTR [rsp+0x8]
  551491:	mov    r8,QWORD PTR [r8+0x4018]
  551498:	cmp    r8,0x155
  55149f:	je     5514cd 
  5514a1:	jb     5510d2 
  5514a7:	lea    rdx,[rip+0x148aea]        # 699f98 
  5514ae:	mov    esi,0x155
  5514b3:	mov    rdi,r8
  5514b6:	call   QWORD PTR [rip+0x14e78c]        # 69fc48 
  5514bc:	xor    eax,eax
  5514be:	add    rsp,0x58
  5514c2:	pop    rbx
  5514c3:	pop    r12
  5514c5:	pop    r13
  5514c7:	pop    r14
  5514c9:	pop    r15
  5514cb:	pop    rbp
  5514cc:	ret
  5514cd:	mov    al,0x1
  5514cf:	jmp    5514be 
  5514d1:	lea    rcx,[rip+0x147998]        # 698e70 
  5514d8:	xor    edi,edi
  5514da:	mov    rsi,QWORD PTR [rsp+0x48]
  5514df:	mov    rdx,r9
  5514e2:	call   QWORD PTR [rip+0x14e798]        # 69fc80 
  5514e8:	mov    rsi,QWORD PTR [rsp+0x38]
  5514ed:	jmp    5514fb 
  5514ef:	mov    rsi,QWORD PTR [rsp+0x30]
  5514f4:	jmp    5514fb 
  5514f6:	mov    rsi,QWORD PTR [rsp+0x40]
  5514fb:	lea    rcx,[rip+0x147986]        # 698e88 
  551502:	mov    rdi,rsi
  551505:	mov    rsi,r9
  551508:	mov    rdx,r9
  55150b:	call   QWORD PTR [rip+0x14e76f]        # 69fc80 
