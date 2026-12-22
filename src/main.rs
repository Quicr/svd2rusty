use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs::File;
use std::io::BufReader;
use xml::reader::{EventReader, XmlEvent};

//use std::num;

//use num_traits::Num;

use convert_case::{Case, Casing};

fn parse_xml_with_xml_rs(
    file_path: &str,
    wanted: &[String],
    pass: u8,
) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let mut inside_peripheral = false;
    let mut wanted_peripheral = false;
    let mut inside_register = false;
    let mut inside_interrupt = false;
    let mut inside_field = false;
    let mut inside_enumerated_value = false;
    let mut inside_name = false;
    let mut inside_value = false;
    let mut inside_bit_offset = false;
    let mut inside_address_offset = false;
    let mut inside_base_ddress = false;
    let mut reg_name = "".to_string();

    let mut last_name = "BAD_NAME".to_string();
    let mut address_offset: i32 = 0;
    let mut prev_address_offset: i32 = 0;
    let mut reserved: i32 = 0;
    let mut register_name = "bad".to_string();
    let mut peripheral_name = "".to_string();
    let mut interrupt_name = "".to_string();
    let mut found_interrupt = false;
    // Shared interrupts are listed under several peripherals, so only emit each one once
    let mut seen_interrupts: HashSet<(String, String)> = HashSet::new();

    let parser = EventReader::new(reader);

    for event in parser {
        match event? {
            XmlEvent::StartElement {
                name, attributes, ..
            } => {
                // Handle start elements
                if name.local_name == "peripheral" {
                    inside_peripheral = true;
                    reserved = 1;
                    found_interrupt = false;
                }
                if name.local_name == "baseAddress" {
                    inside_base_ddress = true;
                }
                if name.local_name == "register" {
                    inside_register = true;
                }
                if name.local_name == "interrupt" {
                    inside_interrupt = true;
                }
                if name.local_name == "field" {
                    inside_field = true;
                    inside_enumerated_value = false;
                }
                if name.local_name == "enumeratedValue" {
                    inside_enumerated_value = true;
                }
                if name.local_name == "name" {
                    inside_name = true;
                }
                if name.local_name == "value" {
                    inside_value = true;
                }
                if name.local_name == "bitOffset" {
                    inside_bit_offset = true;
                }
                if name.local_name == "addressOffset" {
                    inside_address_offset = true;
                }

                //println!("Start Element: {}", name.local_name);
                for _attr in attributes {
                    //println!("  Attribute: {} = {}", attr.name.local_name, attr.value);
                }
            }
            XmlEvent::EndElement { name } => {
                if name.local_name == "peripheral" {
                    if wanted_peripheral {
                        if pass == 1 {
                            println!("}}");
                        }
                        if pass == 2 {
                            println!("}}");
                        }
                        if pass == 4 && !found_interrupt {
                            println!("    // No interrupts listed for {}", peripheral_name);
                        }
                    }
                    inside_peripheral = false;
                    wanted_peripheral = false;
                }

                if name.local_name == "baseAddress" {
                    inside_base_ddress = false;
                }

                if name.local_name == "register" {
                    if wanted_peripheral {
                        if pass == 1 {
                            println!("    }}");
                        }
                    }
                    inside_register = false;

                    if inside_peripheral && wanted_peripheral && (!inside_field) && (pass == 2) {
                        //println!("// ADDRESS prv={} curr={}", prev_address_offset,address_offset);

                        if (address_offset != 0 )  && (prev_address_offset + 4 > address_offset) {
                            println!("// BAD INPUT expected addr {} but got {}", prev_address_offset + 4, address_offset);
                        }

                        while prev_address_offset + 4 < address_offset {
                            println!("    reserved{} : u32 ,", reserved);
                            reserved += 1;
                            prev_address_offset += 4;
                        }

                        if register_name.to_ascii_lowercase() == "ccmr1_input".to_string() {
                            register_name = "ccmr1".to_string();
                        }
                        if register_name.to_ascii_lowercase() == "ccmr1_output".to_string() {
                            register_name = "".to_string();
                        }
                        if register_name.to_ascii_lowercase() == "ccmr2_input".to_string() {
                            register_name = "ccmr2".to_string();
                        }
                        if register_name.to_ascii_lowercase() == "ccmr2_output".to_string() {
                            register_name = "".to_string();
                        }

                        if register_name.len() > 0 {
                            println!("    pub {} : u32 ,", register_name.to_ascii_lowercase());
                            prev_address_offset = address_offset;
                        }
                    }
                }

                if name.local_name == "interrupt" {
                    inside_interrupt = false;
                }

                if name.local_name == "field" {
                    inside_field = false;
                }
                if name.local_name == "enumeratedValue" {
                    inside_enumerated_value = false;
                }
                if name.local_name == "name" {
                    inside_name = false;
                }
                if name.local_name == "value" {
                    inside_value = false;
                }
                if name.local_name == "bitOffset" {
                    inside_bit_offset = false;
                }
                if name.local_name == "addressOffset" {
                    inside_address_offset = false;
                }

                //println!("End Element: {}", name.local_name);
            }
            XmlEvent::Characters(mut content) => {
                if inside_peripheral
                    && (!inside_interrupt)
                    && (!wanted_peripheral)
                    && (!inside_register)
                    && inside_name
                {
                    content = content.to_ascii_uppercase();

                    for w in wanted {
                        // skip the - ones on pass 3
                        if w.starts_with('-') {
                            if pass == 3 {
                                continue;
                            }
                            if content == w[1..].to_string() {
                                wanted_peripheral = true;
                            }
                        }
                        if w.starts_with('+') {
                            if pass != 3 {
                                continue;
                            }
                            if content == w[1..].to_string() {
                                wanted_peripheral = true;
                            }
                        }
                        if content == *w {
                            wanted_peripheral = true;
                        }
                    }

                    if true {
                        if (wanted_peripheral == false ) && ( pass == 3 ) {
                            println!("// Skipped peripheral: {}", content);
                        }
                    }

                    if wanted_peripheral {
                        peripheral_name = content.clone();

                        let mut name = content.clone();
                        if name == "USART1" {
                            name = "USART".to_string();
                        }
                        if name == "USART2" {
                            name = "USART".to_string();
                        }
                        if name == "USART6" {
                            name = "USART".to_string();
                        }

                        if name == "DMA1" {
                            name = "DMA".to_string();
                        }
                        if name == "DMA2" {
                            name = "DMA".to_string();
                        }

                        if name == "TIM1" {
                            name = "TIM_ADV".to_string();
                        }
                        if name == "TIM8" {
                            name = "TIM_ADV".to_string();
                        }

                        if name == "TIM2" {
                            name = "TIM_GEN".to_string();
                        }
                        if name == "TIM3" {
                            name = "TIM_GEN".to_string();
                        }
                        if name == "TIM4" {
                            name = "TIM_GEN".to_string();
                        }
                        if name == "TIM5" {
                            name = "TIM_GEN".to_string();
                        }


                        if name == "GPIOA" {
                            name = "GPIO".to_string();
                        }
                        if name == "GPIOB" {
                            name = "GPIO".to_string();
                        }
                        if name == "GPIOC" {
                            name = "GPIO".to_string();
                        }
                        if name == "GPIOD" {
                            name = "GPIO".to_string();
                        }



                        if name == "I2C1" {
                            name = "I2C".to_string();
                        }
                        if name == "I2C2" {
                            name = "I2C".to_string();
                        }
                        if name == "I2C3" {
                            name = "I2C".to_string();
                        }

                        if name == "SPI1" {
                            name = "SPI".to_string();
                        }
                        
                        if name == "I2S2EXT" {
                            name = "SPI".to_string();
                        }
                        if name == "I2S3EXT" {
                            name = "SPI".to_string();
                        }

                        //reg_name = name.to_ascii_uppercase().clone() + "Reg";
                        reg_name = name.to_case(Case::Pascal).clone() + "Reg";

                        if pass == 1 {
                            println!("");
                            println!("pub mod {} {{", name);
                        }
                        if pass == 2 {
                            println!("");
                            println!("#[repr(C)]");
                            println!("pub struct {} {{", reg_name);
                        }
                        if pass == 3 {
                            println!("");
                            println!("pub const {} :  *mut {} ", content, reg_name);
                        }
                    }
                }
                if inside_peripheral
                    && wanted_peripheral
                    && inside_register
                    && (!inside_field)
                    && inside_name
                {
                    //println!("FOUND Register: {}", content);
                    if pass == 1 {
                        println!("    pub mod {} {{", content.to_ascii_lowercase());
                    }
                    if pass == 2 {
                        register_name = content.clone();
                    }
                }
                if inside_peripheral
                    && wanted_peripheral
                    && inside_register
                    && inside_field
                    && inside_name
                    && !inside_enumerated_value
                {
                    if pass == 1 {
                        last_name = content.clone();
                        //println!("        pub const {} : u8 ", content);
                    }
                }

                if inside_peripheral
                    && wanted_peripheral
                    && inside_register
                    && !inside_field
                    && inside_address_offset
                    && !inside_enumerated_value
                {
                    let v = i32::from_str_radix(content.trim_start_matches("0x"), 16);
                    match v {
                        Ok(val) => {
                            address_offset = val;
                            //println!("// ### parse {}, got {}", content, val);
                        }
                        Err(err) => {
                            println!("// failed to parse {}, got {}", content, err);
                        }
                    }
                }

                if inside_peripheral
                    && wanted_peripheral
                    && inside_register
                    && inside_field
                    && inside_bit_offset
                {
                    //println!("FOUND Offset: {}", content);

                    //inside_field = false;

                    if pass == 1 {
                        println!("        pub const {} : u8 ", last_name);
                        println!("            = {};", content);
                    }
                }

                if inside_peripheral && wanted_peripheral && inside_base_ddress {
                    //println!("FOUND Offset: {}", content);
                    if pass == 3 {
                        println!(" = {} as *mut {};", content, reg_name);
                    }
                }

                if inside_peripheral && wanted_peripheral && inside_interrupt && (pass == 4) {
                    if inside_name {
                        interrupt_name = content.clone();
                    }
                    if inside_value {
                        found_interrupt = true;
                        if seen_interrupts.insert((interrupt_name.clone(), content.clone())) {
                            println!("    pub const {} : u8 = {};", interrupt_name, content);
                        }
                    }
                }

                //println!("Text: {}", content);
            }
            _ => (), // Ignore other events
        }
    }

    Ok(())
}

/// Finds every interrupt in the SVD file, for all peripherals, keyed by interrupt number.
fn collect_interrupts(
    file_path: &str,
) -> Result<BTreeMap<usize, String>, Box<dyn std::error::Error>> {
    let parser = EventReader::new(BufReader::new(File::open(file_path)?));

    let mut interrupts = BTreeMap::new();
    let mut inside_interrupt = false;
    let mut element = String::new();
    let mut name = String::new();

    for event in parser {
        match event? {
            XmlEvent::StartElement { name: tag, .. } => {
                if tag.local_name == "interrupt" {
                    inside_interrupt = true;
                }
                element = tag.local_name;
            }
            XmlEvent::EndElement { name: tag } => {
                if tag.local_name == "interrupt" {
                    inside_interrupt = false;
                }
                element.clear();
            }
            XmlEvent::Characters(content) if inside_interrupt => match element.as_str() {
                "name" => name = content,
                "value" => {
                    let number: usize = content.trim().parse()?;
                    // Shared interrupts are listed under several peripherals
                    if let Some(other) = interrupts.insert(number, name.clone()) {
                        if other != name {
                            return Err(format!(
                                "interrupt {} is named both {} and {}",
                                number, other, name
                            )
                            .into());
                        }
                    }
                }
                _ => (),
            },
            _ => (),
        }
    }

    Ok(interrupts)
}

/// Converts an SVD interrupt name to its handler name, so DMA2_Stream0 is ISRDma2Stream0.
fn isr_name(interrupt: &str) -> String {
    let mut result = "ISR".to_string();
    for part in interrupt.split('_') {
        // Keep the _ between two numbers, so EXTI9_5 does not turn into ISRExti95
        if result.ends_with(|c: char| c.is_ascii_digit())
            && part.starts_with(|c: char| c.is_ascii_digit())
        {
            result.push('_');
        }
        result += &part.to_case(Case::Pascal);
    }
    result
}

/// Reads the device name, such as STM32F405, from the SVD file.
fn device_name(file_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let parser = EventReader::new(BufReader::new(File::open(file_path)?));

    // The cpu, peripherals and so on have a <name> too, so only take <device><name>
    let mut path = Vec::new();

    for event in parser {
        match event? {
            XmlEvent::StartElement { name: tag, .. } => path.push(tag.local_name),
            XmlEvent::EndElement { .. } => {
                path.pop();
            }
            XmlEvent::Characters(content) if path == ["device", "name"] => {
                return Ok(content.trim().to_string());
            }
            _ => (),
        }
    }

    Err("no device name found in the SVD file".into())
}

/// Generates the vector table, with a weak default for each handler.
fn print_isr_table(file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let interrupts = collect_interrupts(file_path)?;
    let Some(last) = interrupts.keys().next_back() else {
        return Err("no interrupts found in the SVD file".into());
    };

    let mut feature = device_name(file_path)?.to_lowercase();
    // The F0x2 SVD covers a family, but the feature names the part we use
    if feature == "stm32f0x2" {
        feature = "stm32f072".to_string();
    }

    println!("");
    println!("/// Interrupt vector table, starting at interrupt 0.");
    println!("///");
    println!("/// Each handler is a weak symbol that goes to ISRDefault. To handle an interrupt,");
    println!("/// define a function with the same name in a different crate from this file:");
    println!("///");
    println!("/// ```ignore");
    println!("/// #[unsafe(no_mangle)]");
    println!("/// pub extern \"C\" fn {}() {{}}", isr_name(&interrupts[last]));
    println!("/// ```");
    println!(
        "#[cfg(all(target_arch = \"arm\", target_os = \"none\", feature = \"{}\"))]",
        feature
    );
    println!("pub mod ISR {{");
    println!("    core::arch::global_asm!(");
    // The aliases only work if ISRDefault is in the same object file, so define it here
    for line in [
        ".pushsection .text.ISRDefault,\\\"ax\\\",%progbits",
        ".global ISRDefault",
        ".type ISRDefault,%function",
        ".thumb_func",
        "ISRDefault:",
        "ldr r0, =Default_Handler",
        "bx r0",
        ".ltorg",
        ".size ISRDefault, . - ISRDefault",
        ".popsection",
    ] {
        println!("        \"{}\",", line);
    }
    for name in interrupts.values() {
        let isr = isr_name(name);
        println!("        \".weak {}\",", isr);
        println!("        \".thumb_set {}, ISRDefault\",", isr);
    }
    println!("    );");
    println!("");
    println!("    unsafe extern \"C\" {{");
    println!("        fn ISRDefault();");
    for name in interrupts.values() {
        println!("        fn {}();", isr_name(name));
    }
    println!("    }}");
    println!("");
    println!("    #[unsafe(link_section = \".vector_table.interrupts\")]");
    println!("    #[unsafe(no_mangle)]");
    println!("    #[used]");
    println!(
        "    pub static __INTERRUPTS: [unsafe extern \"C\" fn(); {}] = [",
        last + 1
    );
    for number in 0..=*last {
        match interrupts.get(&number) {
            Some(name) => println!("        {}, // {}", isr_name(name), number),
            None => println!("        ISRDefault, // {} is not in the SVD file", number),
        }
    }
    println!("    ];");
    println!("}}");

    Ok(())
}

fn main() {
    let mut args: Vec<String> = env::args().collect();

    // --isr asks for the interrupt vector table
    let wants_isr_table = args.iter().any(|a| a == "--isr");
    args.retain(|a| a != "--isr");

    if args.len() < 2 {
        eprintln!("Usage: {} [--isr] <file_path> [+|-]<peripheral>[#] ...", args[0]);
        std::process::exit(1);
    }

    let file_path: &str = &args[1];

    // A # at the end of a peripheral name asks for its interrupt numbers in pass 4.
    // Passes 1 to 3 see the name without the #, and pass 4 sees only the names that
    // had one, without any leading + or - as those only matter to the earlier passes.
    let wanted: Vec<String> = args[2..]
        .iter()
        .map(|w| w.strip_suffix('#').unwrap_or(w).to_string())
        .collect();
    let wanted_interrupts: Vec<String> = args[2..]
        .iter()
        .filter_map(|w| w.strip_suffix('#'))
        .map(|w| w.trim_start_matches(['+', '-']).to_string())
        .collect();

    println!("// DO NOT EDIT. This was generated by svd2rusty");
    println!(
        "//! This module provides definitions for various hardware registers and their fields."
    );
    println!("");
    println!("#![allow(unused)]");
    println!("#![allow(non_snake_case)]");
    println!("#![allow(non_upper_case_globals)]");

    if let Err(err) = parse_xml_with_xml_rs(file_path, &wanted, 1) {
        eprintln!("Error: {}", err);
    }

    if let Err(err) = parse_xml_with_xml_rs(file_path, &wanted, 2) {
        eprintln!("Error: {}", err);
    }

    if let Err(err) = parse_xml_with_xml_rs(file_path, &wanted, 3) {
        eprintln!("Error: {}", err);
    }

    if !wanted_interrupts.is_empty() {
        println!("");
        println!("pub mod IRQ {{");
        if let Err(err) = parse_xml_with_xml_rs(file_path, &wanted_interrupts, 4) {
            eprintln!("Error: {}", err);
        }
        println!("}}");
    }

    if wants_isr_table {
        if let Err(err) = print_isr_table(file_path) {
            eprintln!("Error: {}", err);
            std::process::exit(1);
        }
    }
}
