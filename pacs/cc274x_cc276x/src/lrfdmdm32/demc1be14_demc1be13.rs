#[doc = "Register `DEMC1BE14_DEMC1BE13` reader"]
pub type R = crate::R<Demc1be14Demc1be13Spec>;
#[doc = "Field `CORRVALUED` reader - Internal. Only to be used through TI provided API."]
pub type CorrvaluedR = crate::FieldReader<u16>;
#[doc = "Field `CORRVALUEE` reader - Internal. Only to be used through TI provided API."]
pub type CorrvalueeR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn corrvalued(&self) -> CorrvaluedR {
        CorrvaluedR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn corrvaluee(&self) -> CorrvalueeR {
        CorrvalueeR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demc1be14_demc1be13::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demc1be14Demc1be13Spec;
impl crate::RegisterSpec for Demc1be14Demc1be13Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demc1be14_demc1be13::R`](R) reader structure"]
impl crate::Readable for Demc1be14Demc1be13Spec {}
#[doc = "`reset()` method sets DEMC1BE14_DEMC1BE13 to value 0"]
impl crate::Resettable for Demc1be14Demc1be13Spec {}
