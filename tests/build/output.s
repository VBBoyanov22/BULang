.section __TEXT,__cstring,cstring_literals
L_fmt_int:
    .string "%ld\n"
L_fmt_char:
    .string "%c\n"
L_fmt_str:
    .string "%s\n"
L_str_0:
    .string "Мазна"

.section __TEXT,__text,regular,pure_instructions
.globl _main
.section __TEXT,__text,regular,pure_instructions
_main:
    stp fp, lr, [sp, #-16]!
    mov fp, sp
    sub sp, sp, #16
    adrp x8, L_str_0@PAGE
    add x8, x8, L_str_0@PAGEOFF
    str x8, [fp, #-8]
    sub sp, sp, #16
    ldr x8, [fp, #-8]
    str x8, [sp]
    adrp x0, L_fmt_str@PAGE
    add x0, x0, L_fmt_str@PAGEOFF
    bl _printf
    add sp, sp, #16
    add sp, sp, #16
    mov w0, #0
    ldp fp, lr, [sp], #16
    ret
