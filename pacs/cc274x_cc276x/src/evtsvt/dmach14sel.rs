#[doc = "Register `DMACH14SEL` reader"]
pub type R = crate::R<Dmach14selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 4"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "4: Selects spi2txtrg as channel source"]
    Spi2txtrg = 4,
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
            4 => Some(Ipid::Spi2txtrg),
            _ => None,
        }
    }
    #[doc = "Selects spi2txtrg as channel source"]
    #[inline(always)]
    pub fn is_spi2txtrg(&self) -> bool {
        *self == Ipid::Spi2txtrg
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH14\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach14sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach14selSpec;
impl crate::RegisterSpec for Dmach14selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach14sel::R`](R) reader structure"]
impl crate::Readable for Dmach14selSpec {}
#[doc = "`reset()` method sets DMACH14SEL to value 0x04"]
impl crate::Resettable for Dmach14selSpec {
    const RESET_VALUE: u32 = 0x04;
}
