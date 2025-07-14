use anyhow::Result;
use clap::Parser;
use proc_macro2::TokenStream;
use quote::{format_ident, quote, ToTokens};
use serde::{
    de::{Error, Visitor},
    Deserialize, Deserializer,
};
use std::convert::TryFrom;
use std::fs::File;
use std::io::BufReader;

#[derive(Parser, Debug)]
struct Args {
    filename: String,
}

struct U64Visitor;

impl Visitor<'_> for U64Visitor {
    type Value = u64;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(formatter, "a decimal or hex integer")
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: Error,
    {
        let original = v.to_ascii_lowercase();
        let digits = original.trim_start_matches("0x");
        let radix = if original == digits {
            10 // No 0x prefix => decimal
        } else {
            16 // 0x prefix present => hex
        };

        u64::from_str_radix(digits, radix).map_err(|e| {
            Error::custom(format!(
                "Invalid integer (base {}): {} '{}'",
                radix, e, digits
            ))
        })
    }
}

#[derive(Debug)]
struct U32(u32);

impl<'de> Deserialize<'de> for U32 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer
            .deserialize_str(U64Visitor)
            .map(|n| U32(u32::try_from(n).unwrap()))
    }
}

#[derive(Debug)]
struct Usize(usize);

impl<'de> Deserialize<'de> for Usize {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer
            .deserialize_str(U64Visitor)
            .map(|n| Usize(usize::try_from(n).unwrap()))
    }
}

#[derive(Copy, Clone, Debug)]
enum Access {
    ReadOnly,
    WriteOnly,
    ReadWrite,
}

impl ToTokens for Access {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        match self {
            Self::ReadOnly => tokens.extend(quote! { ReadOnly }),
            Self::WriteOnly => tokens.extend(quote! { WriteOnly }),
            Self::ReadWrite => tokens.extend(quote! { ReadWrite }),
        }
    }
}

impl<'de> Deserialize<'de> for Access {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_str(AccessVisitor)
    }
}

struct AccessVisitor;

impl Visitor<'_> for AccessVisitor {
    type Value = Access;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(formatter, "an Access enum string")
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        match v {
            "read-only" => Ok(Access::ReadOnly),
            "write-only" => Ok(Access::WriteOnly),
            "read-write" => Ok(Access::ReadWrite),
            _ => Err(Error::custom(format!("Invalid access value: {}", v))),
        }
    }
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct Field {
    name: String,
    bit_offset: usize,
    bit_width: usize,
}

impl Field {
    fn to_tokens(&self, access: Access) -> TokenStream {
        let name = format_ident!("{}", self.name);
        let bit_offset = self.bit_offset;
        let bit_width = self.bit_width;

        let access_type = match self.bit_width {
            1 => format_ident!("bool"),
            ..=8 => format_ident!("u8"),
            ..=16 => format_ident!("u16"),
            ..=32 => format_ident!("u16"),
            _ => return Default::default(),
        };

        quote! {
            pub type #name = Field<#access_type, ADDR, #bit_offset, #bit_width, #access>;
        }
    }
}

#[derive(Deserialize, Debug)]
struct Fields {
    #[serde(rename = "field")]
    fields: Vec<Field>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct Register {
    name: String,
    address_offset: Usize,
    // size: Usize, // TODO: Do something with this
    access: Option<Access>,
    fields: Fields,
}

impl ToTokens for Register {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let Some(access) = self.access else { return };

        let name = format_ident!("{}", self.name);
        let address_offset = self.address_offset.0;
        let fields = self.fields.fields.iter().map(|f| f.to_tokens(access));

        tokens.extend(quote! {
            /// #display_name
            mod #name {
                use crate::Field;

                const ADDR: u32 = super::BASE_ADDR + #address_offset;

                #(#fields)*
            }
        })
    }
}

#[derive(Deserialize, Debug)]
struct Registers {
    #[serde(rename = "register")]
    registers: Vec<Register>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct Peripheral {
    name: String,
    base_address: Option<U32>,
    registers: Option<Registers>,
}

impl ToTokens for Peripheral {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let Some(base_address) = self.base_address.as_ref() else {
            return;
        };

        let Some(registers) = self.registers.as_ref() else {
            return;
        };

        let name = format_ident!("{}", self.name);
        let base_addr = base_address.0;
        let registers = registers.registers.iter();

        tokens.extend(quote! {
            mod #name {
                const BASE_ADDR: u32 = #base_addr;

                #(#registers)*
            }
        })
    }
}

#[derive(Deserialize, Debug)]
struct Peripherals {
    #[serde(rename = "peripheral")]
    peripherals: Vec<Peripheral>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct Device {
    peripherals: Peripherals,
}

const PRELUDE: &str = "
struct ReadOnly;
struct WriteOnly;
struct ReadWrite;

trait FromU32 {
    fn from(x: u32) -> Self;
}

impl FromU32 for bool {
    fn from(x: u32) -> Self { x != 0 }
}

impl FromU32 for u8 {
    fn from(x: u32) -> Self { x as Self }
}

impl FromU32 for u16 {
    fn from(x: u32) -> Self { x as Self }
}

#[derive(Default)]
pub struct Field<T, const ADDR: u32, const OFF: usize, const W: usize, A>(
    core::marker::PhantomData<(T, A)>,
);

impl<T, const ADDR: u32, const OFF: usize, const W: usize, A> Field<T, ADDR, OFF, { W }, A>
{
    const ADDRESS: *mut u32 = ADDR as *mut u32;
    const MASK: u32 = ((1 << W) - 1) << OFF;
    const OFFSET: usize = OFF;
}

impl<T, const ADDR: u32, const OFF: usize, const W: usize> Field<T, ADDR, OFF, { W }, ReadOnly>
where
    T: FromU32,
{
    fn read(t: T) -> T {
        let raw = unsafe { Self::ADDRESS.read_volatile() };
        T::from((raw & Self::MASK) >> Self::OFFSET)
    }
}

impl<T, const ADDR: u32, const OFF: usize, const W: usize> Field<T, ADDR, OFF, { W }, WriteOnly>
where
    u32: From<T>,
{
    fn write(t: T) {
        // TODO: Enforce a critical section around this
        let v = u32::from(t) << Self::OFFSET;
        let curr = unsafe { Self::ADDRESS.read_volatile() };
        let next = (curr & !Self::MASK) | (v & Self::MASK);
        unsafe { Self::ADDRESS.write_volatile(next) };
    }
}

impl<T, const ADDR: u32, const OFF: usize, const W: usize> Field<T, ADDR, OFF, { W }, ReadWrite>
where
    u32: From<T>,
{
    fn read(t: T) -> T {
        let raw = unsafe { Self::ADDRESS.read_volatile() };
        T::from((raw & Self::MASK) >> Self::OFFSET)
    }

    fn write(t: T) {
        // TODO: Enforce a critical section around this
        let v = u32::from(t) << Self::OFFSET;
        let curr = unsafe { Self::ADDRESS.read_volatile() };
        let next = (curr & !Self::MASK) | (v & Self::MASK);
        unsafe { Self::ADDRESS.write_volatile(next) };
    }
}
";

fn main() -> Result<()> {
    let args = Args::parse();

    let file = File::open(&args.filename)?;
    let reader = BufReader::new(file);

    let device: Device = serde_xml_rs::from_reader(reader)?;

    let peripherals = device.peripherals.peripherals.iter();
    let tokens = quote! { #(#peripherals)* };
    let ast = syn::parse2(tokens).unwrap();
    let formatted = prettyplease::unparse(&ast);

    println!("{}", PRELUDE);
    println!("{}", formatted);

    Ok(())
}
