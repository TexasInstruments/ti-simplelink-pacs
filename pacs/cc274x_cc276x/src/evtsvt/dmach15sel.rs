#[doc = "Register `DMACH15SEL` reader"]
pub type R = crate::R<Dmach15selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 5"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "5: Selects spi2rxtrg as channel source"]
    Spi2rxtrg = 5,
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
            5 => Some(Ipid::Spi2rxtrg),
            _ => None,
        }
    }
    #[doc = "Selects spi2rxtrg as channel source"]
    #[inline(always)]
    pub fn is_spi2rxtrg(&self) -> bool {
        *self == Ipid::Spi2rxtrg
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH15\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach15sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach15selSpec;
impl crate::RegisterSpec for Dmach15selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach15sel::R`](R) reader structure"]
impl crate::Readable for Dmach15selSpec {}
#[doc = "`reset()` method sets DMACH15SEL to value 0x05"]
impl crate::Resettable for Dmach15selSpec {
    const RESET_VALUE: u32 = 0x05;
}
