#[doc = "Register `DMACH8SEL` reader"]
pub type R = crate::R<Dmach8selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 6"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "6: Selects uart0txtrg as channel source"]
    Uart0txtrg = 6,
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
            6 => Some(Ipid::Uart0txtrg),
            _ => None,
        }
    }
    #[doc = "Selects uart0txtrg as channel source"]
    #[inline(always)]
    pub fn is_uart0txtrg(&self) -> bool {
        *self == Ipid::Uart0txtrg
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH8\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach8sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach8selSpec;
impl crate::RegisterSpec for Dmach8selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach8sel::R`](R) reader structure"]
impl crate::Readable for Dmach8selSpec {}
#[doc = "`reset()` method sets DMACH8SEL to value 0x06"]
impl crate::Resettable for Dmach8selSpec {
    const RESET_VALUE: u32 = 0x06;
}
