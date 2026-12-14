#[doc = "Register `DEMCOHR7` reader"]
pub type R = crate::R<Demcohr7Spec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0x0f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr7::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr7Spec;
impl crate::RegisterSpec for Demcohr7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr7::R`](R) reader structure"]
impl crate::Readable for Demcohr7Spec {}
#[doc = "`reset()` method sets DEMCOHR7 to value 0"]
impl crate::Resettable for Demcohr7Spec {}
