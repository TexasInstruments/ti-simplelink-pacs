#[doc = "Register `DMACH9SEL` reader"]
pub type R = crate::R<Dmach9selSpec>;
#[doc = "Read only selection value\n\nValue on reset: 7"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipid {
    #[doc = "7: Selects uart0rxtrg as channel source"]
    Uart0rxtrg = 7,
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
            7 => Some(Ipid::Uart0rxtrg),
            _ => None,
        }
    }
    #[doc = "Selects uart0rxtrg as channel source"]
    #[inline(always)]
    pub fn is_uart0rxtrg(&self) -> bool {
        *self == Ipid::Uart0rxtrg
    }
}
impl R {
    #[doc = "Bits 0:4 - Read only selection value"]
    #[inline(always)]
    pub fn ipid(&self) -> IpidR {
        IpidR::new((self.bits & 0x1f) as u8)
    }
}
#[doc = "Output Selection for DMA CH9\n\nYou can [`read`](crate::Reg::read) this register and get [`dmach9sel::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dmach9selSpec;
impl crate::RegisterSpec for Dmach9selSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmach9sel::R`](R) reader structure"]
impl crate::Readable for Dmach9selSpec {}
#[doc = "`reset()` method sets DMACH9SEL to value 0x07"]
impl crate::Resettable for Dmach9selSpec {
    const RESET_VALUE: u32 = 0x07;
}
