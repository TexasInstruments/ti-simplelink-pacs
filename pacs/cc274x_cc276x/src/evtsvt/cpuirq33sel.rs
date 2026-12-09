#[doc = "Register `CPUIRQ33SEL` reader"]
pub type R = crate::R<Cpuirq33selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 28"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "28: SPI2 combined interrupt request, interrupt flags can be found here SPI2:MIS"]
    Spi2Comb = 28,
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
#[doc = "Field `PUBID` reader - Read only selection value"]
pub type PubidR = crate::FieldReader<Pubid>;
impl PubidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Pubid> {
        match self.bits {
            28 => Some(Pubid::Spi2Comb),
            _ => None,
        }
    }
    #[doc = "SPI2 combined interrupt request, interrupt flags can be found here SPI2:MIS"]
    #[inline(always)]
    pub fn is_spi2_comb(&self) -> bool {
        *self == Pubid::Spi2Comb
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ33\n\nYou can [`read`](crate::Reg::read) this register and get [`cpuirq33sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq33selSpec;
impl crate::RegisterSpec for Cpuirq33selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq33sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq33selSpec {}
#[doc = "`reset()` method sets CPUIRQ33SEL to value 0x1c"]
impl crate::Resettable for Cpuirq33selSpec {
    const RESET_VALUE: u32 = 0x1c;
}
