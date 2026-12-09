#[doc = "Register `DEMCOHR8` reader"]
pub type R = crate::R<Demcohr8Spec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0x3f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr8::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr8Spec;
impl crate::RegisterSpec for Demcohr8Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr8::R`](R) reader structure"]
impl crate::Readable for Demcohr8Spec {}
#[doc = "`reset()` method sets DEMCOHR8 to value 0"]
impl crate::Resettable for Demcohr8Spec {}
