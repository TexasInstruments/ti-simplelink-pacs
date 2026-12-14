#[doc = "Register `DMACH2SEL` reader"]
pub type R = crate::R<Dmach2selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 12"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "12: Selects lrfdtrg as channel source"]
    Lrfdtrg = 12,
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
            12 => Some(Ipid::Lrfdtrg),
            _ => None,
        }
    }
    #[doc = "Selects lrfdtrg as channel source"]
    #[inline(always)]
    pub fn is_lrfdtrg(&self) -> bool {
        *self == Ipid::Lrfdtrg
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH2\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach2sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach2selSpec;
impl crate::RegisterSpec for Dmach2selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach2sel::R`](R) reader structure"]
impl crate::Readable for Dmach2selSpec {}
#[doc = "`reset()` method sets DMACH2SEL to value 0x0c"]
impl crate::Resettable for Dmach2selSpec {
    const RESET_VALUE: u32 = 0x0c;
}
