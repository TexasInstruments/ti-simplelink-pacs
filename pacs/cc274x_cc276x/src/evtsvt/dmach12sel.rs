#[doc = "Register `DMACH12SEL` reader"]
pub type R = crate::R<Dmach12selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 2"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "2: Selects spi1txtrg as channel source"]
    Spi1txtrg = 2,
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
            2 => Some(Ipid::Spi1txtrg),
            _ => None,
        }
    }
    #[doc = "Selects spi1txtrg as channel source"]
    #[inline(always)]
    pub fn is_spi1txtrg(&self) -> bool {
        *self == Ipid::Spi1txtrg
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH12\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach12sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach12selSpec;
impl crate::RegisterSpec for Dmach12selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach12sel::R`](R) reader structure"]
impl crate::Readable for Dmach12selSpec {}
#[doc = "`reset()` method sets DMACH12SEL to value 0x02"]
impl crate::Resettable for Dmach12selSpec {
    const RESET_VALUE: u32 = 0x02;
}
