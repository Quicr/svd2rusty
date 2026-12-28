
.phony: all


all:
	- mkdir -p gen
	cargo build 
	cargo run -- --isr STM32F0x2.svd  \
	      RCC FLASH WWDG DBGMCU NVIC RTC \
	      USART1 +USART2 \
	      GPIOA +GPIOB  \
	      | rustfmt  > gen/svd_stm32f0x2.rs
	cargo run -- --isr STM32F405.svd  \
	      NVIC NVIC_STIR FPU_CPACR SCB \
	      RCC FLASH WWDG DBG RNG RTC \
	      -USART6 +USART1# +USART2# \
	      TIM1# TIM2# +TIM3 +TIM4 \
	      SPI1# +I2S3EXT \
	      DMA2# +DMA1# \
	      GPIOA +GPIOB +GPIOC +GPIOD \
	      I2C3 +I2C1  \
	      | rustfmt  >  gen/svd_stm32f405.rs


