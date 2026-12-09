#[doc = "Register `DEMFB2P2_DEMFB2P1` reader"]
pub type R = crate::R<Demfb2p2Demfb2p1Spec>;
#[doc = "Register `DEMFB2P2_DEMFB2P1` writer"]
pub type W = crate::W<Demfb2p2Demfb2p1Spec>;
#[doc = "Field `FB2PLLLIMIT` reader - Internal. Only to be used through TI provided API."]
pub type Fb2plllimitR = crate::FieldReader;
#[doc = "Field `FB2PLLLIMIT` writer - Internal. Only to be used through TI provided API."]
pub type Fb2plllimitW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `IIRBW` reader - Internal. Only to be used through TI provided API."]
pub type IirbwR = crate::FieldReader;
#[doc = "Field `IIRBW` writer - Internal. Only to be used through TI provided API."]
pub type IirbwW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `IIRGAIN` reader - Internal. Only to be used through TI provided API."]
pub type IirgainR = crate::FieldReader;
#[doc = "Field `IIRGAIN` writer - Internal. Only to be used through TI provided API."]
pub type IirgainW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `HDISPRS` reader - Internal. Only to be used through TI provided API."]
pub type HdisprsR = crate::FieldReader;
#[doc = "Field `HDISPRS` writer - Internal. Only to be used through TI provided API."]
pub type HdisprsW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `FB2POPEN` reader - Internal. Only to be used through TI provided API."]
pub type Fb2popenR = crate::BitReader;
#[doc = "Field `FB2POPEN` writer - Internal. Only to be used through TI provided API."]
pub type Fb2popenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RBP` reader - Internal. Only to be used through TI provided API."]
pub type RbpR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fb2plllimit(&self) -> Fb2plllimitR {
        Fb2plllimitR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirbw(&self) -> IirbwR {
        IirbwR::new(((self.bits >> 8) & 7) as u8)
    }
    #[doc = "Bits 11:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirgain(&self) -> IirgainR {
        IirgainR::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hdisprs(&self) -> HdisprsR {
        HdisprsR::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fb2popen(&self) -> Fb2popenR {
        Fb2popenR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:26 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rbp(&self) -> RbpR {
        RbpR::new(((self.bits >> 16) & 0x07ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fb2plllimit(&mut self) -> Fb2plllimitW<'_, Demfb2p2Demfb2p1Spec> {
        Fb2plllimitW::new(self, 0)
    }
    #[doc = "Bits 8:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirbw(&mut self) -> IirbwW<'_, Demfb2p2Demfb2p1Spec> {
        IirbwW::new(self, 8)
    }
    #[doc = "Bits 11:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirgain(&mut self) -> IirgainW<'_, Demfb2p2Demfb2p1Spec> {
        IirgainW::new(self, 11)
    }
    #[doc = "Bits 13:14 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn hdisprs(&mut self) -> HdisprsW<'_, Demfb2p2Demfb2p1Spec> {
        HdisprsW::new(self, 13)
    }
    #[doc = "Bit 15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fb2popen(&mut self) -> Fb2popenW<'_, Demfb2p2Demfb2p1Spec> {
        Fb2popenW::new(self, 15)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demfb2p2_demfb2p1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demfb2p2_demfb2p1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demfb2p2Demfb2p1Spec;
impl crate::RegisterSpec for Demfb2p2Demfb2p1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demfb2p2_demfb2p1::R`](R) reader structure"]
impl crate::Readable for Demfb2p2Demfb2p1Spec {}
#[doc = "`write(|w| ..)` method takes [`demfb2p2_demfb2p1::W`](W) writer structure"]
impl crate::Writable for Demfb2p2Demfb2p1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMFB2P2_DEMFB2P1 to value 0"]
impl crate::Resettable for Demfb2p2Demfb2p1Spec {}
