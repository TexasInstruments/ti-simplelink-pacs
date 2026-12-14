#[doc = "Register `CPUIRQ35SEL` reader"]
pub type R = crate::R<Cpuirq35selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 38"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "38: Interrupt event from I2C2, interrupt flags can be found here I2C2:MIS"]
    I2c2Irq = 38,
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
            38 => Some(Pubid::I2c2Irq),
            _ => None,
        }
    }
    #[doc = "Interrupt event from I2C2, interrupt flags can be found here I2C2:MIS"]
    #[inline(always)]
    pub fn is_i2c2_irq(&self) -> bool {
        *self == Pubid::I2c2Irq
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ35\n\nYou can [`read`](crate::Reg::read) this register and get [`cpuirq35sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq35selSpec;
impl crate::RegisterSpec for Cpuirq35selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq35sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq35selSpec {}
#[doc = "`reset()` method sets CPUIRQ35SEL to value 0x26"]
impl crate::Resettable for Cpuirq35selSpec {
    const RESET_VALUE: u32 = 0x26;
}
