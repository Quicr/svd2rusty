# svd2rusty
Convert XML SVD files into constants in rust files 

# Usage 

```
make 
```

To run it directly, pass the SVD file and the peripherals wanted:

```
cargo run STM32F405.svd RCC -USART6 +USART1# DMA2# | rustfmt > out.rs
```

| Form     | Generates                                                         |
|----------|-------------------------------------------------------------------|
| `NAME`   | Field constants, register struct, and pointer to the peripheral   |
| `-NAME`  | Only the field constants and register struct                      |
| `+NAME`  | Only the pointer, for a peripheral sharing another one's struct   |

Add a `#` to the end of any of these to also generate the peripheral's interrupt
numbers. They go in the `IRQ` module, using the names in the SVD file, such as
`IRQ::USART1` or `IRQ::DMA2_Stream0`.
