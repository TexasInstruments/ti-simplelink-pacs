#[doc = "Register `DMACH1SEL` reader"]
pub type R = crate::R<Dmach1selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "1: Selects spi0rxtrg as channel source"]
    Spi0rxtrg = 1,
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
            1 => Some(Ipid::Spi0rxtrg),
            _ => None,
        }
    }
    #[doc = "Selects spi0rxtrg as channel source"]
    #[inline(always)]
    pub fn is_spi0rxtrg(&self) -> bool {
        *self == Ipid::Spi0rxtrg
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH1\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach1sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach1selSpec;
impl crate::RegisterSpec for Dmach1selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach1sel::R`](R) reader structure"]
impl crate::Readable for Dmach1selSpec {}
#[doc = "`reset()` method sets DMACH1SEL to value 0x01"]
impl crate::Resettable for Dmach1selSpec {
    const RESET_VALUE: u32 = 0x01;
}
