#[doc = "Register `DEMHDIS0` reader"]
pub type R = crate::R<Demhdis0Spec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader;
impl R {
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(((self.bits >> 16) & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demhdis0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demhdis0Spec;
impl crate::RegisterSpec for Demhdis0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demhdis0::R`](R) reader structure"]
impl crate::Readable for Demhdis0Spec {}
#[doc = "`reset()` method sets DEMHDIS0 to value 0"]
impl crate::Resettable for Demhdis0Spec {}
