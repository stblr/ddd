#include "KartCrash.hh"

#include "game/OnlineInfo.hh"
#include "game/RaceClient.hh"

void KartCrash::doDecBalloon() {
    RaceClient *raceClient = RaceClient::Instance();
    if (raceClient) {
        u32 index = m_body->getIndex();
        if (!OnlineInfo::Instance().m_karts[index].local) {
            return;
        }

        raceClient->setBattleState(index, MaxRoomKartCount);
    }

    REPLACED(doDecBalloon)();
}
