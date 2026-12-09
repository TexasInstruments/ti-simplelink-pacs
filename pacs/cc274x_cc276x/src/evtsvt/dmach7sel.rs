#[doc = "Register `DMACH7SEL` reader"]
pub type R = crate::R<Dmach7selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 15"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "15: Selects can0trgb as channel source"]
    Can0trgb = 15,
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
            15 => Some(Ipid::Can0trgb),
            _ => None,
        }
    }
    #[doc = "Selects can0trgb as channel source"]
    #[inline(always)]
    pub fn is_can0trgb(&self) -> bool {
        *self == Ipid::Can0trgb
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH7\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach7sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach7selSpec;
impl crate::RegisterSpec for Dmach7selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach7sel::R`](R) reader structure"]
impl crate::Readable for Dmach7selSpec {}
#[doc = "`reset()` method sets DMACH7SEL to value 0x0f"]
impl crate::Resettable for Dmach7selSpec {
    const RESET_VALUE: u32 = 0x0f;
}
