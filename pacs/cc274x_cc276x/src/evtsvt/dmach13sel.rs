#[doc = "Register `DMACH13SEL` reader"]
pub type R = crate::R<Dmach13selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "3: Selects spi1rxtrg as channel source"]
    Spi1rxtrg = 3,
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
            3 => Some(Ipid::Spi1rxtrg),
            _ => None,
        }
    }
    #[doc = "Selects spi1rxtrg as channel source"]
    #[inline(always)]
    pub fn is_spi1rxtrg(&self) -> bool {
        *self == Ipid::Spi1rxtrg
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH13\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach13sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach13selSpec;
impl crate::RegisterSpec for Dmach13selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach13sel::R`](R) reader structure"]
impl crate::Readable for Dmach13selSpec {}
#[doc = "`reset()` method sets DMACH13SEL to value 0x03"]
impl crate::Resettable for Dmach13selSpec {
    const RESET_VALUE: u32 = 0x03;
}
