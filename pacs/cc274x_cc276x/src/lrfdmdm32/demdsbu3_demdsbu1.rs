#[doc = "Register `DEMDSBU3_DEMDSBU1` reader"]
pub type R = crate::R<Demdsbu3Demdsbu1Spec>;
#[doc = "Field `AVGVAL` reader - Internal. Only to be used through TI provided API."]
pub type AvgvalR = crate::FieldReader<u16>;
#[doc = "Field `WRPOUT` reader - Internal. Only to be used through TI provided API."]
pub type WrpoutR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn avgval(&self) -> AvgvalR {
        AvgvalR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn wrpout(&self) -> WrpoutR {
        WrpoutR::new(((self.bits >> 16) & 0x01ff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demdsbu3_demdsbu1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demdsbu3Demdsbu1Spec;
impl crate::RegisterSpec for Demdsbu3Demdsbu1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demdsbu3_demdsbu1::R`](R) reader structure"]
impl crate::Readable for Demdsbu3Demdsbu1Spec {}
#[doc = "`reset()` method sets DEMDSBU3_DEMDSBU1 to value 0"]
impl crate::Resettable for Demdsbu3Demdsbu1Spec {}
