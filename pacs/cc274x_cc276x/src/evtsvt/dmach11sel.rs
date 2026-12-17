#[doc = "Register `DMACH11SEL` reader"]
pub type R = crate::R<Dmach11selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 9"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "9: Selects uart1rxtrg as channel source"]
    Uart1rxtrg = 9,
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
            9 => Some(Ipid::Uart1rxtrg),
            _ => None,
        }
    }
    #[doc = "Selects uart1rxtrg as channel source"]
    #[inline(always)]
    pub fn is_uart1rxtrg(&self) -> bool {
        *self == Ipid::Uart1rxtrg
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH11\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach11sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach11selSpec;
impl crate::RegisterSpec for Dmach11selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach11sel::R`](R) reader structure"]
impl crate::Readable for Dmach11selSpec {}
#[doc = "`reset()` method sets DMACH11SEL to value 0x09"]
impl crate::Resettable for Dmach11selSpec {
    const RESET_VALUE: u32 = 0x09;
}
