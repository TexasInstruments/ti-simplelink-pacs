#[doc = "Register `DMACH3SEL` reader"]
pub type R = crate::R<Dmach3selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 13"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "13: Selects adc0trg as channel source"]
    Adc0trg = 13,
}
impl From<Ipid> for u8 {
    #[inline(always)]
    fn from(variant: Ipid) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ipid {
    type Ux = u8;
}
impl crate::IsEnum for Ipid {}
#[doc = "Field `IPID` reader - Read only selection value"]
pub type IpidR = crate::FieldReader<Ipid>;
impl IpidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ipid> {
        match self.bits {
            13 => Some(Ipid::Adc0trg),
            _ => None,
        }
    }
    #[doc = "Selects adc0trg as channel source"]
    #[inline(always)]
    pub fn is_adc0trg(&self) -> bool {
        *self == Ipid::Adc0trg
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH3\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach3sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach3selSpec;
impl crate::RegisterSpec for Dmach3selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach3sel::R`](R) reader structure"]
impl crate::Readable for Dmach3selSpec {}
#[doc = "`reset()` method sets DMACH3SEL to value 0x0d"]
impl crate::Resettable for Dmach3selSpec {
    const RESET_VALUE: u32 = 0x0d;
}
