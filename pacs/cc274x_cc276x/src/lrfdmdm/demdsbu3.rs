#[doc = "Register `DEMDSBU3` reader"]
pub type R = crate::R<Demdsbu3Spec>;
#[doc = "Field `WRPOUT` reader - Internal. Only to be used through TI provided API."]
pub type WrpoutR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn wrpout(&self) -> WrpoutR {
        WrpoutR::new((self.bits & 0x01ff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demdsbu3::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demdsbu3Spec;
impl crate::RegisterSpec for Demdsbu3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demdsbu3::R`](R) reader structure"]
impl crate::Readable for Demdsbu3Spec {}
#[doc = "`reset()` method sets DEMDSBU3 to value 0"]
impl crate::Resettable for Demdsbu3Spec {}
