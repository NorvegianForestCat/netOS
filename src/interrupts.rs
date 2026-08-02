#![allow(dead_code)]

use lazy_static::lazy_static;
use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame};

use crate::gdt;

lazy_static! {
    static ref IDT: InterruptDescriptorTable = {
        let mut idt: InterruptDescriptorTable = InterruptDescriptorTable::new();

        //idt.divide_error.set_handler_fn(divide_error_exc_h);
        //idt.debug.set_handler_fn(debug_exc_h);
        //idt.non_maskable_interrupt.set_handler_fn(non_maskable_exc_h);
        idt.breakpoint.set_handler_fn(breakpoint_exc_h);
        //idt.overflow.set_handler_fn(overflow_exc_h);
        //idt.bound_range_exceeded.set_handler_fn(bound_range_exceeded_exc_h);
        //idt.invalid_opcode.set_handler_fn(invalid_opcode_exc_h);
        //idt.device_not_available.set_handler_fn(device_not_available_exc_h);
        unsafe {
            idt.double_fault.set_handler_fn(double_fault_exc_h)
            .set_stack_index(gdt::DOUBLE_FAULT_IST_INDEX);
        }
        //idt.invalid_tss.set_handler_fn(invalid_tss_exc_h);
        //idt.segment_not_present.set_handler_fn(segment_not_present_exc_h);
        //idt.stack_segment_fault.set_handler_fn(stack_segment_fault_exc_h);
        //idt.general_protection_fault.set_handler_fn(general_protection_fault_exc_h);
        //idt.page_fault.set_handler_fn(page_fault_exc_h);
        //idt.x87_floating_point.set_handler_fn(x87_floating_point_exc_h);
        //idt.alignment_check.set_handler_fn(alignment_check_exc_h);
        //idt.machine_check.set_handler_fn(machine_check_exc_h);
        //idt.simd_floating_point.set_handler_fn(simd_floating_point_exc_h);
        //idt.virtualization.set_handler_fn(virtualization_exc_h);
        //idt.cp_protection_exception.set_handler_fn(cp_protection_exc_h);
        //idt.hv_injection_exception.set_handler_fn(hv_injection_exc_h);
        //idt.vmm_communication_exception.set_handler_fn(vmm_communication_exc_h);
        //idt.security_exception.set_handler_fn(security_exc_h);

        idt
    };
}

pub fn idt_init() {
    IDT.load();
}

extern "x86-interrupt" fn double_fault_exc_h(
    stack_frame: InterruptStackFrame,
    _error_code: u64,
) -> ! {
    panic!("!!#DF EXCEPTION:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn breakpoint_exc_h(stack_frame: InterruptStackFrame) {
    crate::eprintln!("#BP EXCEPTION:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn divide_error_exc_h(stack_frame: InterruptStackFrame) {
    crate::eprintln!("#DE EXCEPTION:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn debug_exc_h(stack_frame: InterruptStackFrame) {
    crate::eprintln!("#Db EXCEPTION:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn non_maskable_exc_h(stack_frame: InterruptStackFrame) {
    crate::eprintln!("NON-MASKABLE EXCEPTION:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn overflow_exc_h(stack_frame: InterruptStackFrame) {
    crate::eprintln!("#OF EXCEPTION:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn bound_range_exceeded_exc_h(stack_frame: InterruptStackFrame) {
    crate::eprintln!("#BR EXCEPTION:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn invalid_opcode_exc_h(stack_frame: InterruptStackFrame) {
    crate::eprintln!("#UD EXCEPTION:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn device_not_available_exc_h(stack_frame: InterruptStackFrame) {
    crate::eprintln!("#NM EXCEPTION:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn x87_floating_point_exc_h(stack_frame: InterruptStackFrame) {
    crate::eprintln!("#MF EXCEPTION:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn machine_check_exc_h(stack_frame: InterruptStackFrame) -> ! {
    panic!("!!#MC EXCEPTION:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn simd_floating_point_exc_h(stack_frame: InterruptStackFrame) {
    crate::eprintln!("#XF EXCEPTION:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn virtualization_exc_h(stack_frame: InterruptStackFrame) {
    crate::eprintln!("#VE EXCEPTION:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn hv_injection_exc_h(stack_frame: InterruptStackFrame) {
    crate::eprintln!("#HV EXCEPTION:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn invalid_tss_exc_h(stack_frame: InterruptStackFrame, error_code: u64) {
    crate::eprintln!("#TS EXCEPTION WITH CODE {error_code}:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn segment_not_present_exc_h(
    stack_frame: InterruptStackFrame,
    error_code: u64,
) {
    crate::eprintln!("#NP EXCEPTION WITH CODE {error_code}:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn stack_segment_fault_exc_h(
    stack_frame: InterruptStackFrame,
    error_code: u64,
) {
    crate::eprintln!("#SS EXCEPTION WITH CODE {error_code}:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn general_protection_fault_exc_h(
    stack_frame: InterruptStackFrame,
    error_code: u64,
) {
    crate::eprintln!("#GP EXCEPTION WITH CODE {error_code}:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn page_fault_exc_h(stack_frame: InterruptStackFrame, error_code: u64) {
    crate::eprintln!("#PF EXCEPTION WITH CODE {error_code}:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn alignment_check_exc_h(stack_frame: InterruptStackFrame, error_code: u64) {
    crate::eprintln!("#AC EXCEPTION WITH CODE {error_code}:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn cp_protection_exc_h(stack_frame: InterruptStackFrame, error_code: u64) {
    crate::eprintln!("#CP EXCEPTION WITH CODE {error_code}:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn vmm_communication_exc_h(
    stack_frame: InterruptStackFrame,
    error_code: u64,
) {
    crate::eprintln!("#VC EXCEPTION WITH CODE {error_code}:: {:#?}", stack_frame);
}

extern "x86-interrupt" fn security_exc_h(stack_frame: InterruptStackFrame, error_code: u64) {
    crate::eprintln!("#SX EXCEPTION WITH CODE {error_code}:: {:#?}", stack_frame);
}

///=================TESTS======================

#[test_case]
fn test_breakpoint_exc() {
    x86_64::instructions::interrupts::int3();
}
