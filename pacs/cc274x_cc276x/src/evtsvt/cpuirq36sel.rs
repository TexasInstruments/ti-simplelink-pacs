#[doc = "Register `CPUIRQ36SEL` reader"]
pub type R = crate::R<Cpuirq36selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 75"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Pubid {
    #[doc = "75: MCAN1 interrupt event, interrupt flags can be found here MCAN1:MIS0"]
    Can1Irq = 75,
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
            75 => Some(Pubid::Can1Irq),
            _ => None,
        }
    }
    #[doc = "MCAN1 interrupt event, interrupt flags can be found here MCAN1:MIS0"]
    #[inline(always)]
    pub fn is_can1_irq(&self) -> bool {
        *self == Pubid::Can1Irq
    }
}
impl R {
    #[doc = "Bits 0:6 - Read only selection value"]
    #[inline(always)]
    pub fn pubid(&self) -> PubidR {
        PubidR::new((self.bits & 0x7f) as u8)
    }
}
#[doc = "Output Selection for CPU Interrupt CPUIRQ36\n\nYou can [`read`](crate::Reg::read) this register and get [`cpuirq36sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cpuirq36selSpec;
impl crate::RegisterSpec for Cpuirq36selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cpuirq36sel::R`](R) reader structure"]
impl crate::Readable for Cpuirq36selSpec {}
#[doc = "`reset()` method sets CPUIRQ36SEL to value 0x4b"]
impl crate::Resettable for Cpuirq36selSpec {
    const RESET_VALUE: u32 = 0x4b;
}
