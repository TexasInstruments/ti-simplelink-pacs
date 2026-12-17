#[doc = "Register `DEMCOHR6` reader"]
pub type R = crate::R<Demcohr6Spec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0x3f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr6::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr6Spec;
impl crate::RegisterSpec for Demcohr6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr6::R`](R) reader structure"]
impl crate::Readable for Demcohr6Spec {}
#[doc = "`reset()` method sets DEMCOHR6 to value 0"]
impl crate::Resettable for Demcohr6Spec {}
