ENTRY(start)

PHDRS {
  /* Correctly set the types and permissions */
  boot PT_LOAD FLAGS(7); /* PF_R | PF_W | PF_X */
  rodata PT_LOAD FLAGS(4); /* PF_R */
}

SECTIONS {
    . = 1M;

    .boot : ALIGN(8)
    {
        /* ensure that the multiboot header is at the beginning */
        *(.multiboot_header)
    } :boot

    .text :
    {
        *(.text)
    }
    
    .bss :
    {
        *(.bss)
    }


    .rodata : ALIGN(8)
    {
        *(.rodata)
    } :rodata
    
    /* /DISCARD/ : {
        *(.eh_frame)
        *(.text.rust_eh_personality)
    } */
}