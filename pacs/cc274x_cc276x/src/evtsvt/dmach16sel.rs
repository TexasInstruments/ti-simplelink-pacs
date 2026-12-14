#[doc = "Register `DMACH16SEL` reader"]
pub type R = crate::R<Dmach16selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 16"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "16: Selects can1trga as channel source"]
    Can1trga = 16,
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
            16 => Some(Ipid::Can1trga),
            _ => None,
        }
    }
    #[doc = "Selects can1trga as channel source"]
    #[inline(always)]
    pub fn is_can1trga(&self) -> bool {
        *self == Ipid::Can1trga
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH16\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach16sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach16selSpec;
impl crate::RegisterSpec for Dmach16selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach16sel::R`](R) reader structure"]
impl crate::Readable for Dmach16selSpec {}
#[doc = "`reset()` method sets DMACH16SEL to value 0x10"]
impl crate::Resettable for Dmach16selSpec {
    const RESET_VALUE: u32 = 0x10;
}
