.section __TEXT,__cstring,cstring_literals
L_fmt_int:
    .string "%ld\n"
L_fmt_char:
    .string "%c\n"
L_fmt_str:
    .string "%s\n"
L_str_0:
    .string "Bulang"

.section __TEXT,__text,regular,pure_instructions
.globl _main
.section __TEXT,__text,regular,pure_instructions
_main:
    stp fp, lr, [sp, #-16]!
    mov fp, sp
    sub sp, sp, #48
    mov x8, #1
    str x8, [fp, #-8]
    adrp x8, L_str_0@PAGE
    add x8, x8, L_str_0@PAGEOFF
    str x8, [fp, #-16]
    mov w8, #66
    str w8, [fp, #-24]
    mov w8, #1
    str w8, [fp, #-32]
    sub sp, sp, #16
    ldr x8, [fp, #-8]
    str x8, [sp]
    adrp x0, L_fmt_int@PAGE
    add x0, x0, L_fmt_int@PAGEOFF
    bl _printf
    add sp, sp, #16
    sub sp, sp, #16
    ldr x8, [fp, #-16]
    str x8, [sp]
    adrp x0, L_fmt_str@PAGE
    add x0, x0, L_fmt_str@PAGEOFF
    bl _printf
    add sp, sp, #16
    sub sp, sp, #16
    ldr w8, [fp, #-24]
    str w8, [sp]
    adrp x0, L_fmt_char@PAGE
    add x0, x0, L_fmt_char@PAGEOFF
    bl _printf
    add sp, sp, #16
    sub sp, sp, #16
    ldr x8, [fp, #-32]
    str x8, [sp]
    adrp x0, L_fmt_int@PAGE
    add x0, x0, L_fmt_int@PAGEOFF
    bl _printf
    add sp, sp, #16
    add sp, sp, #48
    mov w0, #0
    ldp fp, lr, [sp], #16
    ret
