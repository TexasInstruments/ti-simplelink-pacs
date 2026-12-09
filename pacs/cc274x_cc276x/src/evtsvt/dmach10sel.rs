#[doc = "Register `DMACH10SEL` reader"]
pub type R = crate::R<Dmach10selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 8"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "8: Selects uart1txtrg as channel source"]
    Uart1txtrg = 8,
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
            8 => Some(Ipid::Uart1txtrg),
            _ => None,
        }
    }
    #[doc = "Selects uart1txtrg as channel source"]
    #[inline(always)]
    pub fn is_uart1txtrg(&self) -> bool {
        *self == Ipid::Uart1txtrg
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH10\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach10sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach10selSpec;
impl crate::RegisterSpec for Dmach10selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach10sel::R`](R) reader structure"]
impl crate::Readable for Dmach10selSpec {}
#[doc = "`reset()` method sets DMACH10SEL to value 0x08"]
impl crate::Resettable for Dmach10selSpec {
    const RESET_VALUE: u32 = 0x08;
}
