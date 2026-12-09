#[doc = "Register `DMACH6SEL` reader"]
pub type R = crate::R<Dmach6selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 14"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "14: Selects can0trga as channel source"]
    Can0trga = 14,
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
            14 => Some(Ipid::Can0trga),
            _ => None,
        }
    }
    #[doc = "Selects can0trga as channel source"]
    #[inline(always)]
    pub fn is_can0trga(&self) -> bool {
        *self == Ipid::Can0trga
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH6\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach6sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach6selSpec;
impl crate::RegisterSpec for Dmach6selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach6sel::R`](R) reader structure"]
impl crate::Readable for Dmach6selSpec {}
#[doc = "`reset()` method sets DMACH6SEL to value 0x0e"]
impl crate::Resettable for Dmach6selSpec {
    const RESET_VALUE: u32 = 0x0e;
}
