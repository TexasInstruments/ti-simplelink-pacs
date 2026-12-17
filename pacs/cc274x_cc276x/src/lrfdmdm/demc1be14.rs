#[doc = "Register `DEMC1BE14` reader"]
pub type R = crate::R<Demc1be14Spec>;
#[doc = "Field `CORRVALUEE` reader - Internal. Only to be used through TI provided API."]
pub type CorrvalueeR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn corrvaluee(&self) -> CorrvalueeR {
        CorrvalueeR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1be14::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be14Spec;
impl crate::RegisterSpec for Demc1be14Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be14::R`](R) reader structure"]
impl crate::Readable for Demc1be14Spec {}
#[doc = "`reset()` method sets DEMC1BE14 to value 0"]
impl crate::Resettable for Demc1be14Spec {}
