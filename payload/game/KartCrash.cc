#include "KartCrash.hh"

#include "game/KartBody.hh"
#include "game/OnlineInfo.hh"
#include "game/RaceClient.hh"

void KartCrash::doDecBalloon() {
    RaceClient *raceClient = RaceClient::Instance();
    if (!raceClient) {
        REPLACED(doDecBalloon)();
        return;
    }

    u32 index = m_body->getIndex();
    if (OnlineInfo::Instance().m_karts[index].local) {
        raceClient->pushBattleState(index, MaxRoomKartCount);
    }
}
