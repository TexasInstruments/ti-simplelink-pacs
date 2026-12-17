#[doc = "Register `DMACH0SEL` reader"]
pub type R = crate::R<Dmach0selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "0: Selects spi0txtrg as channel source"]
    Spi0txtrg = 0,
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
            0 => Some(Ipid::Spi0txtrg),
            _ => None,
        }
    }
    #[doc = "Selects spi0txtrg as channel source"]
    #[inline(always)]
    pub fn is_spi0txtrg(&self) -> bool {
        *self == Ipid::Spi0txtrg
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH0\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach0sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach0selSpec;
impl crate::RegisterSpec for Dmach0selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach0sel::R`](R) reader structure"]
impl crate::Readable for Dmach0selSpec {}
#[doc = "`reset()` method sets DMACH0SEL to value 0"]
impl crate::Resettable for Dmach0selSpec {}
