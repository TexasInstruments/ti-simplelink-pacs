#[doc = "Register `DMACH4SEL` reader"]
pub type R = crate::R<Dmach4selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 10"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "10: Selects laestrga as channel source"]
    Laestrga = 10,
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
            10 => Some(Ipid::Laestrga),
            _ => None,
        }
    }
    #[doc = "Selects laestrga as channel source"]
    #[inline(always)]
    pub fn is_laestrga(&self) -> bool {
        *self == Ipid::Laestrga
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH4\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach4sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach4selSpec;
impl crate::RegisterSpec for Dmach4selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach4sel::R`](R) reader structure"]
impl crate::Readable for Dmach4selSpec {}
#[doc = "`reset()` method sets DMACH4SEL to value 0x0a"]
impl crate::Resettable for Dmach4selSpec {
    const RESET_VALUE: u32 = 0x0a;
}
