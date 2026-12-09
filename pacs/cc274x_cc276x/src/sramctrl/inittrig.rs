#[doc = "Register `INITTRIG` reader"]
pub type R = crate::R<InittrigSpec>;
#[doc = "Register `INITTRIG` writer"]
pub type W = crate::W<InittrigSpec>;
#[doc = "Field `TRG` reader - Trigger Initilization. All banks with its INIT.SEL\\[x\\] bit set to 1 will be initilizaed. This bit will auto clear once initlization is complete"]
pub type TrgR = crate::BitReader;
#[doc = "Field `TRG` writer - Trigger Initilization. All banks with its INIT.SEL\\[x\\] bit set to 1 will be initilizaed. This bit will auto clear once initlization is complete"]
pub type TrgW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Trigger Initilization. All banks with its INIT.SEL\\[x\\] bit set to 1 will be initilizaed. This bit will auto clear once initlization is complete"]
    #[inline(always)]
    pub fn trg(&self) -> TrgR {
        TrgR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Trigger Initilization. All banks with its INIT.SEL\\[x\\] bit set to 1 will be initilizaed. This bit will auto clear once initlization is complete"]
    #[inline(always)]
    pub fn trg(&mut self) -> TrgW<'_, InittrigSpec> {
        TrgW::new(self, 0)
    }
}
#[doc = "Initilizataion Trigger Register\n\nYou can [`read`](crate::Reg::read) this register and get [`inittrig::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`inittrig::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InittrigSpec;
impl crate::RegisterSpec for InittrigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`inittrig::R`](R) reader structure"]
impl crate::Readable for InittrigSpec {}
#[doc = "`write(|w| ..)` method takes [`inittrig::W`](W) writer structure"]
impl crate::Writable for InittrigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets INITTRIG to value 0"]
impl crate::Resettable for InittrigSpec {}
