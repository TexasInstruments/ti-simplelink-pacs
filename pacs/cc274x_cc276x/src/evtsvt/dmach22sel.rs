#[doc = "Register `DMACH22SEL` reader"]
pub type R = crate::R<Dmach22selSpec>;
#[doc = "Register `DMACH22SEL` writer"]
pub type W = crate::W<Dmach22selSpec>;
#[doc = "Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "82: SRAM ECC SEC event"]
    SramSvt = 82,
    #[doc = "77: APU IRQ"]
    ApuIrq = 77,
    #[doc = "76: MCAN1 general event, interrupt flags can be found here MCAN1:MIS1"]
    Can1Evt = 76,
    #[doc = "75: MCAN1 interrupt event, interrupt flags can be found here MCAN1:MIS0"]
    Can1Irq = 75,
    #[doc = "74: MCAN0 general event, interrupt flags can be found here MCAN0:MIS1"]
    Can0Evt = 74,
    #[doc = "73: MCAN0 interrupt event, interrupt flags can be found here MCAN0:MIS0"]
    Can0Irq = 73,
    #[doc = "72: I2S interrupt event, controlled by I2S:IRQMASK"]
    I2sIrq = 72,
    #[doc = "71: LGPT3 ADC trigger event, controlled by LGPT3:ADCTRG setting"]
    Lgpt3Adc = 71,
    #[doc = "70: LGPT3 DMA request event, controlled by LGPT3:DMA setting"]
    Lgpt3Dma = 70,
    #[doc = "69: LGPT3 combined interrupt, interrupt flags are found here LGPT3:MIS"]
    Lgpt3Comb = 69,
    #[doc = "68: LGPT3 compare/capture output event 2, controlled by LGPT3:C2CFG setting"]
    Lgpt3c2 = 68,
    #[doc = "67: LGPT3 compare/capture output event 1, controlled by LGPT3:C1CFG setting"]
    Lgpt3c1 = 67,
    #[doc = "66: LGPT3 compare/capture output event 0, controlled by LGPT3:C0CFG setting"]
    Lgpt3c0 = 66,
    #[doc = "65: LGPT2 ADC trigger event, controlled by LGPT2:ADCTRG setting"]
    Lgpt2Adc = 65,
    #[doc = "64: LGPT2 DMA request event, controlled by LGPT2:DMA setting"]
    Lgpt2Dma = 64,
    #[doc = "63: LGPT2 combined interrupt, interrupt flags are found here LGPT2:MIS"]
    Lgpt2Comb = 63,
    #[doc = "62: LGPT0 compare/capture output event 2, controlled by LGPT2:C2CFG setting"]
    Lgpt2c2 = 62,
    #[doc = "61: LGPT2 compare/capture output event 1, controlled by LGPT2:C1CFG setting"]
    Lgpt2c1 = 61,
    #[doc = "60: LGPT2 compare/capture output event 0, controlled by LGPT2:C0CFG setting"]
    Lgpt2c0 = 60,
    #[doc = "59: LGPT1 ADC trigger event, controlled by LGPT1:ADCTRG setting"]
    Lgpt1Adc = 59,
    #[doc = "58: LGPT1 DMA request event, controlled by LGPT1:DMA setting"]
    Lgpt1Dma = 58,
    #[doc = "57: LGPT1 compare/capture output event 2, controlled by LGPT1:C2CFG setting"]
    Lgpt1c2 = 57,
    #[doc = "56: LGPT1 compare/capture output event 1, controlled by LGPT1:C1CFG setting"]
    Lgpt1c1 = 56,
    #[doc = "55: LGPT1 compare/capture output event 0, controlled by LGPT1:C0CFG setting"]
    Lgpt1c0 = 55,
    #[doc = "54: LGPT0 ADC trigger event, controlled by LGPT0:ADCTRG setting"]
    Lgpt0Adc = 54,
    #[doc = "53: LGPT0 DMA request event, controlled by LGPT0:DMA setting"]
    Lgpt0Dma = 53,
    #[doc = "52: LGPT0 compare/capture output event 2, controlled by LGPT0:C2CFG setting"]
    Lgpt0c2 = 52,
    #[doc = "51: LGPT0 compare/capture output event 1, controlled by LGPT0:C1CFG setting"]
    Lgpt0c1 = 51,
    #[doc = "50: LGPT0 compare/capture output event 0, controlled by LGPT0:C0CFG setting"]
    Lgpt0c0 = 50,
    #[doc = "49: LGPT1 combined interrupt, interrupt flags are found here LGPT1:MIS"]
    Lgpt1Comb = 49,
    #[doc = "48: LGPT0 combined interrupt, interrupt flags are found here LGPT0:MIS"]
    Lgpt0Comb = 48,
    #[doc = "47: SYSTIM Channel 5 event"]
    Systim5 = 47,
    #[doc = "46: SYSTIM Channel 4 event, event flag is SYSTIM:MIS.EVT4"]
    Systim4 = 46,
    #[doc = "45: SYSTIM Channel 3 event, event flag is SYSTIM:MIS.EVT3"]
    Systim3 = 45,
    #[doc = "44: SYSTIM Channel 2 event, event flag is SYSTIM:MIS.EVT2"]
    Systim2 = 44,
    #[doc = "43: SYSTIM Channel 1 event, event flag is SYSTIM:MIS.EVT1"]
    Systim1 = 43,
    #[doc = "42: SYSTIM Channel 0 event, event flag is SYSTIM:MIS.EVT0"]
    Systim0 = 42,
    #[doc = "41: SYSTIM interrupt driven by synchroinizing LFTICK signal to SVT clock"]
    SystimLt = 41,
    #[doc = "40: SYSTIM heartbeat, can be set by SYSTIM:TIMEBIT"]
    SystimHb = 40,
    #[doc = "39: SYSTIM combined interrupt, interrupt flags are found here SYSTIM:MIS"]
    SystimComb = 39,
    #[doc = "38: Interrupt event from I2C2, interrupt flags can be found here I2C2:MIS"]
    I2c2Irq = 38,
    #[doc = "37: Interrupt event from I2C1, interrupt flags can be found here I2C1:MIS"]
    I2c1Irq = 37,
    #[doc = "36: Interrupt event from I2C0, interrupt flags can be found here I2C0:MIS"]
    I2c0Irq = 36,
    #[doc = "35: UART1 combined interrupt, interrupt flags are found here UART0:MIS"]
    Uart1Comb = 35,
    #[doc = "34: UART0 combined interrupt, interrupt flags are found here UART0:MIS"]
    Uart0Comb = 34,
    #[doc = "33: AES accelerator combined interrupt request, interrupt flags can be found here AES:MIS"]
    AesComb = 33,
    #[doc = "32: DMA bus error, corresponds to DMA:ERROR.STATUS"]
    DmaErr = 32,
    #[doc = "31: DMA combined done interrupt, corresponding flags can be found here DMA:REQDONE"]
    DmaDoneComb = 31,
    #[doc = "30: ADC general published event, interrupt flags can be found here ADC:MIS1"]
    AdcEvt = 30,
    #[doc = "29: ADC combined interrupt request, interrupt flags can be found here ADC:MIS0"]
    AdcComb = 29,
    #[doc = "28: SPI2 combined interrupt request, interrupt flags can be found here SPI2:MIS"]
    Spi2Comb = 28,
    #[doc = "27: SPI1 combined interrupt request, interrupt flags can be found here SPI1:MIS"]
    Spi1Comb = 27,
    #[doc = "26: SPI0 combined interrupt request, interrupt flags can be found here SPI0:MIS"]
    Spi0Comb = 26,
    #[doc = "25: LRFD interrupt to SYSTIM, controlled by LRFDDBELL:SYSTIMOEV.SRC2"]
    LrfdEvt2 = 25,
    #[doc = "24: LRFD interrupt to SYSTIM, controlled by LRFDDBELL:SYSTIMOEV.SRC1"]
    LrfdEvt1 = 24,
    #[doc = "23: LRFD interrupt to SYSTIM, controlled by LRFDDBELL:SYSTIMOEV.SRC0"]
    LrfdEvt0 = 23,
    #[doc = "22: LRFD combined event, interrupt flags can be found here LRFDDBELL:MIS2"]
    LrfdIrq2 = 22,
    #[doc = "21: LRFD combined event, interrupt flags can be found here LRFDDBELL:MIS1"]
    LrfdIrq1 = 21,
    #[doc = "20: LRFD combined event, interrupt flags can be found here LRFDDBELL:MIS0"]
    LrfdIrq0 = 20,
    #[doc = "19: NoWrapper Flash interrupt indicating that the flash operation has completed, interrupt flags can be found here FLASH:MIS"]
    FlashIrq = 19,
    #[doc = "18: GPIO generic published event 1, controlled by GPIO:EVTCFG"]
    GpioEvt1 = 18,
    #[doc = "17: GPIO generic published event 0, controlled by GPIO:EVTCFG"]
    GpioEvt0 = 17,
    #[doc = "16: GPIO combined wake up interrupt, interrupt flags can be found here GPIO:MIS"]
    GpioComb = 16,
    #[doc = "7: IOC synchronous combined event, controlled by IOC:EVTCFG"]
    AonIocComb = 7,
    #[doc = "6: AON LPCMP interrupt, controlled by SYS0:LPCMPCFG"]
    AonLpcmpIrq = 6,
    #[doc = "5: DebugSS combined interrupt, interrupt flags can be found here DBGSS:MIS"]
    AonDbgComb = 5,
    #[doc = "4: AON_RTC event, controlled by the RTC:IMASK setting"]
    AonRtcComb = 4,
    #[doc = "3: CKMD combined interrupt request, interrupt flags can be found here CKMD:MIS"]
    AonCkmComb = 3,
    #[doc = "2: PMU combined interrupt request for BATMON, interrupt flags can be found here PMUD:EVENT"]
    AonPmuComb = 2,
    #[doc = "0: Always inactive"]
    None = 0,
}
impl From<Pubid> for u8 {
    #[inline(always)]
    fn from(variant: Pubid) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Pubid {
    type Ux = u8;
}
impl crate::IsEnum for Pubid {}
#[doc = "Field `PUBID` reader - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
pub type PubidR = crate::FieldReader<Pubid>;
impl PubidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pubid> {
        match self.bits {
            82 => Some(Pubid::SramSvt),
            77 => Some(Pubid::ApuIrq),
            76 => Some(Pubid::Can1Evt),
            75 => Some(Pubid::Can1Irq),
            74 => Some(Pubid::Can0Evt),
            73 => Some(Pubid::Can0Irq),
            72 => Some(Pubid::I2sIrq),
            71 => Some(Pubid::Lgpt3Adc),
            70 => Some(Pubid::Lgpt3Dma),
            69 => Some(Pubid::Lgpt3Comb),
            68 => Some(Pubid::Lgpt3c2),
            67 => Some(Pubid::Lgpt3c1),
            66 => Some(Pubid::Lgpt3c0),
            65 => Some(Pubid::Lgpt2Adc),
            64 => Some(Pubid::Lgpt2Dma),
            63 => Some(Pubid::Lgpt2Comb),
            62 => Some(Pubid::Lgpt2c2),
            61 => Some(Pubid::Lgpt2c1),
            60 => Some(Pubid::Lgpt2c0),
            59 => Some(Pubid::Lgpt1Adc),
            58 => Some(Pubid::Lgpt1Dma),
            57 => Some(Pubid::Lgpt1c2),
            56 => Some(Pubid::Lgpt1c1),
            55 => Some(Pubid::Lgpt1c0),
            54 => Some(Pubid::Lgpt0Adc),
            53 => Some(Pubid::Lgpt0Dma),
            52 => Some(Pubid::Lgpt0c2),
            51 => Some(Pubid::Lgpt0c1),
            50 => Some(Pubid::Lgpt0c0),
            49 => Some(Pubid::Lgpt1Comb),
            48 => Some(Pubid::Lgpt0Comb),
            47 => Some(Pubid::Systim5),
            46 => Some(Pubid::Systim4),
            45 => Some(Pubid::Systim3),
            44 => Some(Pubid::Systim2),
            43 => Some(Pubid::Systim1),
            42 => Some(Pubid::Systim0),
            41 => Some(Pubid::SystimLt),
            40 => Some(Pubid::SystimHb),
            39 => Some(Pubid::SystimComb),
            38 => Some(Pubid::I2c2Irq),
            37 => Some(Pubid::I2c1Irq),
            36 => Some(Pubid::I2c0Irq),
            35 => Some(Pubid::Uart1Comb),
            34 => Some(Pubid::Uart0Comb),
            33 => Some(Pubid::AesComb),
            32 => Some(Pubid::DmaErr),
            31 => Some(Pubid::DmaDoneComb),
            30 => Some(Pubid::AdcEvt),
            29 => Some(Pubid::AdcComb),
            28 => Some(Pubid::Spi2Comb),
            27 => Some(Pubid::Spi1Comb),
            26 => Some(Pubid::Spi0Comb),
            25 => Some(Pubid::LrfdEvt2),
            24 => Some(Pubid::LrfdEvt1),
            23 => Some(Pubid::LrfdEvt0),
            22 => Some(Pubid::LrfdIrq2),
            21 => Some(Pubid::LrfdIrq1),
            20 => Some(Pubid::LrfdIrq0),
            19 => Some(Pubid::FlashIrq),
            18 => Some(Pubid::GpioEvt1),
            17 => Some(Pubid::GpioEvt0),
            16 => Some(Pubid::GpioComb),
            7 => Some(Pubid::AonIocComb),
            6 => Some(Pubid::AonLpcmpIrq),
            5 => Some(Pubid::AonDbgComb),
            4 => Some(Pubid::AonRtcComb),
            3 => Some(Pubid::AonCkmComb),
            2 => Some(Pubid::AonPmuComb),
            0 => Some(Pubid::None),
            _ => None,
        }
    }
    #[doc = "SRAM ECC SEC event"]
    #[inline(always)]
    pub fn is_sram_svt(&self) -> bool {
        *self == Pubid::SramSvt
    }
    #[doc = "APU IRQ"]
    #[inline(always)]
    pub fn is_apu_irq(&self) -> bool {
        *self == Pubid::ApuIrq
    }
    #[doc = "MCAN1 general event, interrupt flags can be found here MCAN1:MIS1"]
    #[inline(always)]
    pub fn is_can1_evt(&self) -> bool {
        *self == Pubid::Can1Evt
    }
    #[doc = "MCAN1 interrupt event, interrupt flags can be found here MCAN1:MIS0"]
    #[inline(always)]
    pub fn is_can1_irq(&self) -> bool {
        *self == Pubid::Can1Irq
    }
    #[doc = "MCAN0 general event, interrupt flags can be found here MCAN0:MIS1"]
    #[inline(always)]
    pub fn is_can0_evt(&self) -> bool {
        *self == Pubid::Can0Evt
    }
    #[doc = "MCAN0 interrupt event, interrupt flags can be found here MCAN0:MIS0"]
    #[inline(always)]
    pub fn is_can0_irq(&self) -> bool {
        *self == Pubid::Can0Irq
    }
    #[doc = "I2S interrupt event, controlled by I2S:IRQMASK"]
    #[inline(always)]
    pub fn is_i2s_irq(&self) -> bool {
        *self == Pubid::I2sIrq
    }
    #[doc = "LGPT3 ADC trigger event, controlled by LGPT3:ADCTRG setting"]
    #[inline(always)]
    pub fn is_lgpt3_adc(&self) -> bool {
        *self == Pubid::Lgpt3Adc
    }
    #[doc = "LGPT3 DMA request event, controlled by LGPT3:DMA setting"]
    #[inline(always)]
    pub fn is_lgpt3_dma(&self) -> bool {
        *self == Pubid::Lgpt3Dma
    }
    #[doc = "LGPT3 combined interrupt, interrupt flags are found here LGPT3:MIS"]
    #[inline(always)]
    pub fn is_lgpt3_comb(&self) -> bool {
        *self == Pubid::Lgpt3Comb
    }
    #[doc = "LGPT3 compare/capture output event 2, controlled by LGPT3:C2CFG setting"]
    #[inline(always)]
    pub fn is_lgpt3c2(&self) -> bool {
        *self == Pubid::Lgpt3c2
    }
    #[doc = "LGPT3 compare/capture output event 1, controlled by LGPT3:C1CFG setting"]
    #[inline(always)]
    pub fn is_lgpt3c1(&self) -> bool {
        *self == Pubid::Lgpt3c1
    }
    #[doc = "LGPT3 compare/capture output event 0, controlled by LGPT3:C0CFG setting"]
    #[inline(always)]
    pub fn is_lgpt3c0(&self) -> bool {
        *self == Pubid::Lgpt3c0
    }
    #[doc = "LGPT2 ADC trigger event, controlled by LGPT2:ADCTRG setting"]
    #[inline(always)]
    pub fn is_lgpt2_adc(&self) -> bool {
        *self == Pubid::Lgpt2Adc
    }
    #[doc = "LGPT2 DMA request event, controlled by LGPT2:DMA setting"]
    #[inline(always)]
    pub fn is_lgpt2_dma(&self) -> bool {
        *self == Pubid::Lgpt2Dma
    }
    #[doc = "LGPT2 combined interrupt, interrupt flags are found here LGPT2:MIS"]
    #[inline(always)]
    pub fn is_lgpt2_comb(&self) -> bool {
        *self == Pubid::Lgpt2Comb
    }
    #[doc = "LGPT0 compare/capture output event 2, controlled by LGPT2:C2CFG setting"]
    #[inline(always)]
    pub fn is_lgpt2c2(&self) -> bool {
        *self == Pubid::Lgpt2c2
    }
    #[doc = "LGPT2 compare/capture output event 1, controlled by LGPT2:C1CFG setting"]
    #[inline(always)]
    pub fn is_lgpt2c1(&self) -> bool {
        *self == Pubid::Lgpt2c1
    }
    #[doc = "LGPT2 compare/capture output event 0, controlled by LGPT2:C0CFG setting"]
    #[inline(always)]
    pub fn is_lgpt2c0(&self) -> bool {
        *self == Pubid::Lgpt2c0
    }
    #[doc = "LGPT1 ADC trigger event, controlled by LGPT1:ADCTRG setting"]
    #[inline(always)]
    pub fn is_lgpt1_adc(&self) -> bool {
        *self == Pubid::Lgpt1Adc
    }
    #[doc = "LGPT1 DMA request event, controlled by LGPT1:DMA setting"]
    #[inline(always)]
    pub fn is_lgpt1_dma(&self) -> bool {
        *self == Pubid::Lgpt1Dma
    }
    #[doc = "LGPT1 compare/capture output event 2, controlled by LGPT1:C2CFG setting"]
    #[inline(always)]
    pub fn is_lgpt1c2(&self) -> bool {
        *self == Pubid::Lgpt1c2
    }
    #[doc = "LGPT1 compare/capture output event 1, controlled by LGPT1:C1CFG setting"]
    #[inline(always)]
    pub fn is_lgpt1c1(&self) -> bool {
        *self == Pubid::Lgpt1c1
    }
    #[doc = "LGPT1 compare/capture output event 0, controlled by LGPT1:C0CFG setting"]
    #[inline(always)]
    pub fn is_lgpt1c0(&self) -> bool {
        *self == Pubid::Lgpt1c0
    }
    #[doc = "LGPT0 ADC trigger event, controlled by LGPT0:ADCTRG setting"]
    #[inline(always)]
    pub fn is_lgpt0_adc(&self) -> bool {
        *self == Pubid::Lgpt0Adc
    }
    #[doc = "LGPT0 DMA request event, controlled by LGPT0:DMA setting"]
    #[inline(always)]
    pub fn is_lgpt0_dma(&self) -> bool {
        *self == Pubid::Lgpt0Dma
    }
    #[doc = "LGPT0 compare/capture output event 2, controlled by LGPT0:C2CFG setting"]
    #[inline(always)]
    pub fn is_lgpt0c2(&self) -> bool {
        *self == Pubid::Lgpt0c2
    }
    #[doc = "LGPT0 compare/capture output event 1, controlled by LGPT0:C1CFG setting"]
    #[inline(always)]
    pub fn is_lgpt0c1(&self) -> bool {
        *self == Pubid::Lgpt0c1
    }
    #[doc = "LGPT0 compare/capture output event 0, controlled by LGPT0:C0CFG setting"]
    #[inline(always)]
    pub fn is_lgpt0c0(&self) -> bool {
        *self == Pubid::Lgpt0c0
    }
    #[doc = "LGPT1 combined interrupt, interrupt flags are found here LGPT1:MIS"]
    #[inline(always)]
    pub fn is_lgpt1_comb(&self) -> bool {
        *self == Pubid::Lgpt1Comb
    }
    #[doc = "LGPT0 combined interrupt, interrupt flags are found here LGPT0:MIS"]
    #[inline(always)]
    pub fn is_lgpt0_comb(&self) -> bool {
        *self == Pubid::Lgpt0Comb
    }
    #[doc = "SYSTIM Channel 5 event"]
    #[inline(always)]
    pub fn is_systim5(&self) -> bool {
        *self == Pubid::Systim5
    }
    #[doc = "SYSTIM Channel 4 event, event flag is SYSTIM:MIS.EVT4"]
    #[inline(always)]
    pub fn is_systim4(&self) -> bool {
        *self == Pubid::Systim4
    }
    #[doc = "SYSTIM Channel 3 event, event flag is SYSTIM:MIS.EVT3"]
    #[inline(always)]
    pub fn is_systim3(&self) -> bool {
        *self == Pubid::Systim3
    }
    #[doc = "SYSTIM Channel 2 event, event flag is SYSTIM:MIS.EVT2"]
    #[inline(always)]
    pub fn is_systim2(&self) -> bool {
        *self == Pubid::Systim2
    }
    #[doc = "SYSTIM Channel 1 event, event flag is SYSTIM:MIS.EVT1"]
    #[inline(always)]
    pub fn is_systim1(&self) -> bool {
        *self == Pubid::Systim1
    }
    #[doc = "SYSTIM Channel 0 event, event flag is SYSTIM:MIS.EVT0"]
    #[inline(always)]
    pub fn is_systim0(&self) -> bool {
        *self == Pubid::Systim0
    }
    #[doc = "SYSTIM interrupt driven by synchroinizing LFTICK signal to SVT clock"]
    #[inline(always)]
    pub fn is_systim_lt(&self) -> bool {
        *self == Pubid::SystimLt
    }
    #[doc = "SYSTIM heartbeat, can be set by SYSTIM:TIMEBIT"]
    #[inline(always)]
    pub fn is_systim_hb(&self) -> bool {
        *self == Pubid::SystimHb
    }
    #[doc = "SYSTIM combined interrupt, interrupt flags are found here SYSTIM:MIS"]
    #[inline(always)]
    pub fn is_systim_comb(&self) -> bool {
        *self == Pubid::SystimComb
    }
    #[doc = "Interrupt event from I2C2, interrupt flags can be found here I2C2:MIS"]
    #[inline(always)]
    pub fn is_i2c2_irq(&self) -> bool {
        *self == Pubid::I2c2Irq
    }
    #[doc = "Interrupt event from I2C1, interrupt flags can be found here I2C1:MIS"]
    #[inline(always)]
    pub fn is_i2c1_irq(&self) -> bool {
        *self == Pubid::I2c1Irq
    }
    #[doc = "Interrupt event from I2C0, interrupt flags can be found here I2C0:MIS"]
    #[inline(always)]
    pub fn is_i2c0_irq(&self) -> bool {
        *self == Pubid::I2c0Irq
    }
    #[doc = "UART1 combined interrupt, interrupt flags are found here UART0:MIS"]
    #[inline(always)]
    pub fn is_uart1_comb(&self) -> bool {
        *self == Pubid::Uart1Comb
    }
    #[doc = "UART0 combined interrupt, interrupt flags are found here UART0:MIS"]
    #[inline(always)]
    pub fn is_uart0_comb(&self) -> bool {
        *self == Pubid::Uart0Comb
    }
    #[doc = "AES accelerator combined interrupt request, interrupt flags can be found here AES:MIS"]
    #[inline(always)]
    pub fn is_aes_comb(&self) -> bool {
        *self == Pubid::AesComb
    }
    #[doc = "DMA bus error, corresponds to DMA:ERROR.STATUS"]
    #[inline(always)]
    pub fn is_dma_err(&self) -> bool {
        *self == Pubid::DmaErr
    }
    #[doc = "DMA combined done interrupt, corresponding flags can be found here DMA:REQDONE"]
    #[inline(always)]
    pub fn is_dma_done_comb(&self) -> bool {
        *self == Pubid::DmaDoneComb
    }
    #[doc = "ADC general published event, interrupt flags can be found here ADC:MIS1"]
    #[inline(always)]
    pub fn is_adc_evt(&self) -> bool {
        *self == Pubid::AdcEvt
    }
    #[doc = "ADC combined interrupt request, interrupt flags can be found here ADC:MIS0"]
    #[inline(always)]
    pub fn is_adc_comb(&self) -> bool {
        *self == Pubid::AdcComb
    }
    #[doc = "SPI2 combined interrupt request, interrupt flags can be found here SPI2:MIS"]
    #[inline(always)]
    pub fn is_spi2_comb(&self) -> bool {
        *self == Pubid::Spi2Comb
    }
    #[doc = "SPI1 combined interrupt request, interrupt flags can be found here SPI1:MIS"]
    #[inline(always)]
    pub fn is_spi1_comb(&self) -> bool {
        *self == Pubid::Spi1Comb
    }
    #[doc = "SPI0 combined interrupt request, interrupt flags can be found here SPI0:MIS"]
    #[inline(always)]
    pub fn is_spi0_comb(&self) -> bool {
        *self == Pubid::Spi0Comb
    }
    #[doc = "LRFD interrupt to SYSTIM, controlled by LRFDDBELL:SYSTIMOEV.SRC2"]
    #[inline(always)]
    pub fn is_lrfd_evt2(&self) -> bool {
        *self == Pubid::LrfdEvt2
    }
    #[doc = "LRFD interrupt to SYSTIM, controlled by LRFDDBELL:SYSTIMOEV.SRC1"]
    #[inline(always)]
    pub fn is_lrfd_evt1(&self) -> bool {
        *self == Pubid::LrfdEvt1
    }
    #[doc = "LRFD interrupt to SYSTIM, controlled by LRFDDBELL:SYSTIMOEV.SRC0"]
    #[inline(always)]
    pub fn is_lrfd_evt0(&self) -> bool {
        *self == Pubid::LrfdEvt0
    }
    #[doc = "LRFD combined event, interrupt flags can be found here LRFDDBELL:MIS2"]
    #[inline(always)]
    pub fn is_lrfd_irq2(&self) -> bool {
        *self == Pubid::LrfdIrq2
    }
    #[doc = "LRFD combined event, interrupt flags can be found here LRFDDBELL:MIS1"]
    #[inline(always)]
    pub fn is_lrfd_irq1(&self) -> bool {
        *self == Pubid::LrfdIrq1
    }
    #[doc = "LRFD combined event, interrupt flags can be found here LRFDDBELL:MIS0"]
    #[inline(always)]
    pub fn is_lrfd_irq0(&self) -> bool {
        *self == Pubid::LrfdIrq0
    }
    #[doc = "NoWrapper Flash interrupt indicating that the flash operation has completed, interrupt flags can be found here FLASH:MIS"]
    #[inline(always)]
    pub fn is_flash_irq(&self) -> bool {
        *self == Pubid::FlashIrq
    }
    #[doc = "GPIO generic published event 1, controlled by GPIO:EVTCFG"]
    #[inline(always)]
    pub fn is_gpio_evt1(&self) -> bool {
        *self == Pubid::GpioEvt1
    }
    #[doc = "GPIO generic published event 0, controlled by GPIO:EVTCFG"]
    #[inline(always)]
    pub fn is_gpio_evt0(&self) -> bool {
        *self == Pubid::GpioEvt0
    }
    #[doc = "GPIO combined wake up interrupt, interrupt flags can be found here GPIO:MIS"]
    #[inline(always)]
    pub fn is_gpio_comb(&self) -> bool {
        *self == Pubid::GpioComb
    }
    #[doc = "IOC synchronous combined event, controlled by IOC:EVTCFG"]
    #[inline(always)]
    pub fn is_aon_ioc_comb(&self) -> bool {
        *self == Pubid::AonIocComb
    }
    #[doc = "AON LPCMP interrupt, controlled by SYS0:LPCMPCFG"]
    #[inline(always)]
    pub fn is_aon_lpcmp_irq(&self) -> bool {
        *self == Pubid::AonLpcmpIrq
    }
    #[doc = "DebugSS combined interrupt, interrupt flags can be found here DBGSS:MIS"]
    #[inline(always)]
    pub fn is_aon_dbg_comb(&self) -> bool {
        *self == Pubid::AonDbgComb
    }
    #[doc = "AON_RTC event, controlled by the RTC:IMASK setting"]
    #[inline(always)]
    pub fn is_aon_rtc_comb(&self) -> bool {
        *self == Pubid::AonRtcComb
    }
    #[doc = "CKMD combined interrupt request, interrupt flags can be found here CKMD:MIS"]
    #[inline(always)]
    pub fn is_aon_ckm_comb(&self) -> bool {
        *self == Pubid::AonCkmComb
    }
    #[doc = "PMU combined interrupt request for BATMON, interrupt flags can be found here PMUD:EVENT"]
    #[inline(always)]
    pub fn is_aon_pmu_comb(&self) -> bool {
        *self == Pubid::AonPmuComb
    }
    #[doc = "Always inactive"]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == Pubid::None
    }
}
#[doc = "Field `PUBID` writer - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
pub type PubidW<'a, REG> = crate::FieldWriter<'a, REG, 7, Pubid>;
impl<'a, REG> PubidW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "SRAM ECC SEC event"]
    #[inline(always)]
    pub fn sram_svt(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::SramSvt)
    }
    #[doc = "APU IRQ"]
    #[inline(always)]
    pub fn apu_irq(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::ApuIrq)
    }
    #[doc = "MCAN1 general event, interrupt flags can be found here MCAN1:MIS1"]
    #[inline(always)]
    pub fn can1_evt(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Can1Evt)
    }
    #[doc = "MCAN1 interrupt event, interrupt flags can be found here MCAN1:MIS0"]
    #[inline(always)]
    pub fn can1_irq(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Can1Irq)
    }
    #[doc = "MCAN0 general event, interrupt flags can be found here MCAN0:MIS1"]
    #[inline(always)]
    pub fn can0_evt(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Can0Evt)
    }
    #[doc = "MCAN0 interrupt event, interrupt flags can be found here MCAN0:MIS0"]
    #[inline(always)]
    pub fn can0_irq(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Can0Irq)
    }
    #[doc = "I2S interrupt event, controlled by I2S:IRQMASK"]
    #[inline(always)]
    pub fn i2s_irq(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::I2sIrq)
    }
    #[doc = "LGPT3 ADC trigger event, controlled by LGPT3:ADCTRG setting"]
    #[inline(always)]
    pub fn lgpt3_adc(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt3Adc)
    }
    #[doc = "LGPT3 DMA request event, controlled by LGPT3:DMA setting"]
    #[inline(always)]
    pub fn lgpt3_dma(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt3Dma)
    }
    #[doc = "LGPT3 combined interrupt, interrupt flags are found here LGPT3:MIS"]
    #[inline(always)]
    pub fn lgpt3_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt3Comb)
    }
    #[doc = "LGPT3 compare/capture output event 2, controlled by LGPT3:C2CFG setting"]
    #[inline(always)]
    pub fn lgpt3c2(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt3c2)
    }
    #[doc = "LGPT3 compare/capture output event 1, controlled by LGPT3:C1CFG setting"]
    #[inline(always)]
    pub fn lgpt3c1(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt3c1)
    }
    #[doc = "LGPT3 compare/capture output event 0, controlled by LGPT3:C0CFG setting"]
    #[inline(always)]
    pub fn lgpt3c0(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt3c0)
    }
    #[doc = "LGPT2 ADC trigger event, controlled by LGPT2:ADCTRG setting"]
    #[inline(always)]
    pub fn lgpt2_adc(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt2Adc)
    }
    #[doc = "LGPT2 DMA request event, controlled by LGPT2:DMA setting"]
    #[inline(always)]
    pub fn lgpt2_dma(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt2Dma)
    }
    #[doc = "LGPT2 combined interrupt, interrupt flags are found here LGPT2:MIS"]
    #[inline(always)]
    pub fn lgpt2_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt2Comb)
    }
    #[doc = "LGPT0 compare/capture output event 2, controlled by LGPT2:C2CFG setting"]
    #[inline(always)]
    pub fn lgpt2c2(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt2c2)
    }
    #[doc = "LGPT2 compare/capture output event 1, controlled by LGPT2:C1CFG setting"]
    #[inline(always)]
    pub fn lgpt2c1(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt2c1)
    }
    #[doc = "LGPT2 compare/capture output event 0, controlled by LGPT2:C0CFG setting"]
    #[inline(always)]
    pub fn lgpt2c0(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt2c0)
    }
    #[doc = "LGPT1 ADC trigger event, controlled by LGPT1:ADCTRG setting"]
    #[inline(always)]
    pub fn lgpt1_adc(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt1Adc)
    }
    #[doc = "LGPT1 DMA request event, controlled by LGPT1:DMA setting"]
    #[inline(always)]
    pub fn lgpt1_dma(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt1Dma)
    }
    #[doc = "LGPT1 compare/capture output event 2, controlled by LGPT1:C2CFG setting"]
    #[inline(always)]
    pub fn lgpt1c2(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt1c2)
    }
    #[doc = "LGPT1 compare/capture output event 1, controlled by LGPT1:C1CFG setting"]
    #[inline(always)]
    pub fn lgpt1c1(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt1c1)
    }
    #[doc = "LGPT1 compare/capture output event 0, controlled by LGPT1:C0CFG setting"]
    #[inline(always)]
    pub fn lgpt1c0(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt1c0)
    }
    #[doc = "LGPT0 ADC trigger event, controlled by LGPT0:ADCTRG setting"]
    #[inline(always)]
    pub fn lgpt0_adc(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt0Adc)
    }
    #[doc = "LGPT0 DMA request event, controlled by LGPT0:DMA setting"]
    #[inline(always)]
    pub fn lgpt0_dma(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt0Dma)
    }
    #[doc = "LGPT0 compare/capture output event 2, controlled by LGPT0:C2CFG setting"]
    #[inline(always)]
    pub fn lgpt0c2(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt0c2)
    }
    #[doc = "LGPT0 compare/capture output event 1, controlled by LGPT0:C1CFG setting"]
    #[inline(always)]
    pub fn lgpt0c1(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt0c1)
    }
    #[doc = "LGPT0 compare/capture output event 0, controlled by LGPT0:C0CFG setting"]
    #[inline(always)]
    pub fn lgpt0c0(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt0c0)
    }
    #[doc = "LGPT1 combined interrupt, interrupt flags are found here LGPT1:MIS"]
    #[inline(always)]
    pub fn lgpt1_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt1Comb)
    }
    #[doc = "LGPT0 combined interrupt, interrupt flags are found here LGPT0:MIS"]
    #[inline(always)]
    pub fn lgpt0_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Lgpt0Comb)
    }
    #[doc = "SYSTIM Channel 5 event"]
    #[inline(always)]
    pub fn systim5(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Systim5)
    }
    #[doc = "SYSTIM Channel 4 event, event flag is SYSTIM:MIS.EVT4"]
    #[inline(always)]
    pub fn systim4(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Systim4)
    }
    #[doc = "SYSTIM Channel 3 event, event flag is SYSTIM:MIS.EVT3"]
    #[inline(always)]
    pub fn systim3(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Systim3)
    }
    #[doc = "SYSTIM Channel 2 event, event flag is SYSTIM:MIS.EVT2"]
    #[inline(always)]
    pub fn systim2(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Systim2)
    }
    #[doc = "SYSTIM Channel 1 event, event flag is SYSTIM:MIS.EVT1"]
    #[inline(always)]
    pub fn systim1(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Systim1)
    }
    #[doc = "SYSTIM Channel 0 event, event flag is SYSTIM:MIS.EVT0"]
    #[inline(always)]
    pub fn systim0(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Systim0)
    }
    #[doc = "SYSTIM interrupt driven by synchroinizing LFTICK signal to SVT clock"]
    #[inline(always)]
    pub fn systim_lt(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::SystimLt)
    }
    #[doc = "SYSTIM heartbeat, can be set by SYSTIM:TIMEBIT"]
    #[inline(always)]
    pub fn systim_hb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::SystimHb)
    }
    #[doc = "SYSTIM combined interrupt, interrupt flags are found here SYSTIM:MIS"]
    #[inline(always)]
    pub fn systim_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::SystimComb)
    }
    #[doc = "Interrupt event from I2C2, interrupt flags can be found here I2C2:MIS"]
    #[inline(always)]
    pub fn i2c2_irq(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::I2c2Irq)
    }
    #[doc = "Interrupt event from I2C1, interrupt flags can be found here I2C1:MIS"]
    #[inline(always)]
    pub fn i2c1_irq(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::I2c1Irq)
    }
    #[doc = "Interrupt event from I2C0, interrupt flags can be found here I2C0:MIS"]
    #[inline(always)]
    pub fn i2c0_irq(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::I2c0Irq)
    }
    #[doc = "UART1 combined interrupt, interrupt flags are found here UART0:MIS"]
    #[inline(always)]
    pub fn uart1_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Uart1Comb)
    }
    #[doc = "UART0 combined interrupt, interrupt flags are found here UART0:MIS"]
    #[inline(always)]
    pub fn uart0_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Uart0Comb)
    }
    #[doc = "AES accelerator combined interrupt request, interrupt flags can be found here AES:MIS"]
    #[inline(always)]
    pub fn aes_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::AesComb)
    }
    #[doc = "DMA bus error, corresponds to DMA:ERROR.STATUS"]
    #[inline(always)]
    pub fn dma_err(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::DmaErr)
    }
    #[doc = "DMA combined done interrupt, corresponding flags can be found here DMA:REQDONE"]
    #[inline(always)]
    pub fn dma_done_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::DmaDoneComb)
    }
    #[doc = "ADC general published event, interrupt flags can be found here ADC:MIS1"]
    #[inline(always)]
    pub fn adc_evt(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::AdcEvt)
    }
    #[doc = "ADC combined interrupt request, interrupt flags can be found here ADC:MIS0"]
    #[inline(always)]
    pub fn adc_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::AdcComb)
    }
    #[doc = "SPI2 combined interrupt request, interrupt flags can be found here SPI2:MIS"]
    #[inline(always)]
    pub fn spi2_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Spi2Comb)
    }
    #[doc = "SPI1 combined interrupt request, interrupt flags can be found here SPI1:MIS"]
    #[inline(always)]
    pub fn spi1_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Spi1Comb)
    }
    #[doc = "SPI0 combined interrupt request, interrupt flags can be found here SPI0:MIS"]
    #[inline(always)]
    pub fn spi0_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::Spi0Comb)
    }
    #[doc = "LRFD interrupt to SYSTIM, controlled by LRFDDBELL:SYSTIMOEV.SRC2"]
    #[inline(always)]
    pub fn lrfd_evt2(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::LrfdEvt2)
    }
    #[doc = "LRFD interrupt to SYSTIM, controlled by LRFDDBELL:SYSTIMOEV.SRC1"]
    #[inline(always)]
    pub fn lrfd_evt1(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::LrfdEvt1)
    }
    #[doc = "LRFD interrupt to SYSTIM, controlled by LRFDDBELL:SYSTIMOEV.SRC0"]
    #[inline(always)]
    pub fn lrfd_evt0(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::LrfdEvt0)
    }
    #[doc = "LRFD combined event, interrupt flags can be found here LRFDDBELL:MIS2"]
    #[inline(always)]
    pub fn lrfd_irq2(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::LrfdIrq2)
    }
    #[doc = "LRFD combined event, interrupt flags can be found here LRFDDBELL:MIS1"]
    #[inline(always)]
    pub fn lrfd_irq1(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::LrfdIrq1)
    }
    #[doc = "LRFD combined event, interrupt flags can be found here LRFDDBELL:MIS0"]
    #[inline(always)]
    pub fn lrfd_irq0(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::LrfdIrq0)
    }
    #[doc = "NoWrapper Flash interrupt indicating that the flash operation has completed, interrupt flags can be found here FLASH:MIS"]
    #[inline(always)]
    pub fn flash_irq(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::FlashIrq)
    }
    #[doc = "GPIO generic published event 1, controlled by GPIO:EVTCFG"]
    #[inline(always)]
    pub fn gpio_evt1(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::GpioEvt1)
    }
    #[doc = "GPIO generic published event 0, controlled by GPIO:EVTCFG"]
    #[inline(always)]
    pub fn gpio_evt0(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::GpioEvt0)
    }
    #[doc = "GPIO combined wake up interrupt, interrupt flags can be found here GPIO:MIS"]
    #[inline(always)]
    pub fn gpio_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::GpioComb)
    }
    #[doc = "IOC synchronous combined event, controlled by IOC:EVTCFG"]
    #[inline(always)]
    pub fn aon_ioc_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::AonIocComb)
    }
    #[doc = "AON LPCMP interrupt, controlled by SYS0:LPCMPCFG"]
    #[inline(always)]
    pub fn aon_lpcmp_irq(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::AonLpcmpIrq)
    }
    #[doc = "DebugSS combined interrupt, interrupt flags can be found here DBGSS:MIS"]
    #[inline(always)]
    pub fn aon_dbg_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::AonDbgComb)
    }
    #[doc = "AON_RTC event, controlled by the RTC:IMASK setting"]
    #[inline(always)]
    pub fn aon_rtc_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::AonRtcComb)
    }
    #[doc = "CKMD combined interrupt request, interrupt flags can be found here CKMD:MIS"]
    #[inline(always)]
    pub fn aon_ckm_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::AonCkmComb)
    }
    #[doc = "PMU combined interrupt request for BATMON, interrupt flags can be found here PMUD:EVENT"]
    #[inline(always)]
    pub fn aon_pmu_comb(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::AonPmuComb)
    }
    #[doc = "Always inactive"]
    #[inline(always)]
    pub fn none(self) -> &'a mut crate::W<REG> {
        self.variant(Pubid::None)
    }
}
#[doc = "Field `EDGDETDIS` reader - Edge detect disable. 0: Enabled. 1: Disabled"]
pub type EdgdetdisR = crate::BitReader;
#[doc = "Field `EDGDETDIS` writer - Edge detect disable. 0: Enabled. 1: Disabled"]
pub type EdgdetdisW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:6 - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bit 16 - Edge detect disable. 0: Enabled. 1: Disabled"]
    #[inline(always)]
    pub fn edgdetdis(&self) -> EdgdetdisR {
        EdgdetdisR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:6 - Read/write selection value. Writing any other value than values defined by a ENUM may result in undefined behavior."]
    #[inline(always)]
    pub fn pubid(&mut self) -> PubidW<'_, Dmach22selSpec> {
        PubidW::new(self, 0)
    }
    #[doc = "Bit 16 - Edge detect disable. 0: Enabled. 1: Disabled"]
    #[inline(always)]
    pub fn edgdetdis(&mut self) -> EdgdetdisW<'_, Dmach22selSpec> {
        EdgdetdisW::new(self, 16)
    }
}
#[doc = "Output Selection for DMA CH22\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach22sel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmach22sel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach22selSpec;
impl crate::RegisterSpec for Dmach22selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach22sel::R`](R) reader structure"]
impl crate::Readable for Dmach22selSpec {}
#[doc = "`write(|w| ..)` method takes [`dmach22sel::W`](W) writer structure"]
impl crate::Writable for Dmach22selSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACH22SEL to value 0"]
impl crate::Resettable for Dmach22selSpec {}
