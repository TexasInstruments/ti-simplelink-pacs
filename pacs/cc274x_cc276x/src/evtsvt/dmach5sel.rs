#[doc = "Register `DMACH5SEL` reader"]
pub type R = crate::R<Dmach5selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 11"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "11: Selects laestrgb as channel source"]
    Laestrgb = 11,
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
            11 => Some(Ipid::Laestrgb),
            _ => None,
        }
    }
    #[doc = "Selects laestrgb as channel source"]
    #[inline(always)]
    pub fn is_laestrgb(&self) -> bool {
        *self == Ipid::Laestrgb
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH5\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach5sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach5selSpec;
impl crate::RegisterSpec for Dmach5selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach5sel::R`](R) reader structure"]
impl crate::Readable for Dmach5selSpec {}
#[doc = "`reset()` method sets DMACH5SEL to value 0x0b"]
impl crate::Resettable for Dmach5selSpec {
    const RESET_VALUE: u32 = 0x0b;
}
