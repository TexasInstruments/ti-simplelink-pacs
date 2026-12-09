#[doc = "Register `DEMDSBU0` reader"]
pub type R = crate::R<Demdsbu0Spec>;
#[doc = "Field `RDPOUT` reader - Internal. Only to be used through TI provided API."]
pub type RdpoutR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 16:24 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rdpout(&self) -> RdpoutR {
        RdpoutR::new(((self.bits >> 16) & 0x01ff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demdsbu0::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demdsbu0Spec;
impl crate::RegisterSpec for Demdsbu0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demdsbu0::R`](R) reader structure"]
impl crate::Readable for Demdsbu0Spec {}
#[doc = "`reset()` method sets DEMDSBU0 to value 0x01ff_0000"]
impl crate::Resettable for Demdsbu0Spec {
    const RESET_VALUE: u32 = 0x01ff_0000;
}
