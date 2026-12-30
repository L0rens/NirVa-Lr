import QtQuick
import QtMultimedia

Item {
    SoundEffect {
        id: song
        source: "Ember.wav"
        onStatusChanged: {
            if (status === SoundEffect.Ready) play()
            if (status === SoundEffect.Error) console.warn("Nivra: Ember unavailable")
        }
    }
    Component.onDestruction: song.stop()
}
