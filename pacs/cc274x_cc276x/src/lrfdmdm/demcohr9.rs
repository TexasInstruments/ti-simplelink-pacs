#[doc = "Register `DEMCOHR9` reader"]
pub type R = crate::R<Demcohr9Spec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0x1fff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr9::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr9Spec;
impl crate::RegisterSpec for Demcohr9Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr9::R`](R) reader structure"]
impl crate::Readable for Demcohr9Spec {}
#[doc = "`reset()` method sets DEMCOHR9 to value 0"]
impl crate::Resettable for Demcohr9Spec {}
