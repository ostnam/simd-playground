section .text

fib:
    cmp rdi, 1
    jbe one
    dec rdi
    push rdi
    call fib
    pop rdi
    dec rdi
    push rax
    call fib
    pop rdi
    add rax, rdi
    ret
one:
    mov rax, rdi
    ret

global _start
_start:
    mov rdi, 40
    call fib
    mov rdi, rax
    mov rax, 60
    syscall
