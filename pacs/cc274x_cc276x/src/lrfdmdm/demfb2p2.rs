#[doc = "Register `DEMFB2P2` reader"]
pub type R = crate::R<Demfb2p2Spec>;
#[doc = "Register `DEMFB2P2` writer"]
pub type W = crate::W<Demfb2p2Spec>;
#[doc = "Field `RBP` reader - Internal. Only to be used through TI provided API."]
pub type RbpR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rbp(&self) -> RbpR {
        RbpR::new((self.bits & 0x07ff) as u16)
    }
}
impl W {}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demfb2p2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demfb2p2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demfb2p2Spec;
impl crate::RegisterSpec for Demfb2p2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demfb2p2::R`](R) reader structure"]
impl crate::Readable for Demfb2p2Spec {}
#[doc = "`write(|w| ..)` method takes [`demfb2p2::W`](W) writer structure"]
impl crate::Writable for Demfb2p2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMFB2P2 to value 0"]
impl crate::Resettable for Demfb2p2Spec {}
