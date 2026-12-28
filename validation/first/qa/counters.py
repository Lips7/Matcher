import ctypes as c
import os,platform
machine=platform.machine()
if machine=='x86_64':
    libc=c.CDLL(None,use_errno=True)
    for name,config in [('cycles',0),('instructions',1)]:
        attr=(c.c_uint64*16)()
        attr[0]=c.sizeof(attr)<<32
        attr[1]=config
        attr[5]=1|32|64
        fd=libc.syscall(298,c.byref(attr),0,-1,-1,0)
        if fd>=0:
            os.close(fd)
            print(name,'available')
        else: print(name,os.strerror(c.get_errno()))
