#pragma once

#include "game/KartBody.hh"

class KartCrash {
public:
    void REPLACED(doDecBalloon)();
    REPLACE void doDecBalloon();

private:
    KartBody *m_body;
    u8 _04[0x14 - 0x04];
};
size_assert(KartCrash, 0x14);
