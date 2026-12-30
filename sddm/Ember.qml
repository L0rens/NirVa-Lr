import QtQuick
import QtMultimedia

Item {
    id: ember
    property bool started: false
    MediaDevices { id: devices }
    MediaPlayer {
        id: song
        source: Qt.resolvedUrl("Ember.wav")
        audioOutput: AudioOutput { id: sink }
        onErrorOccurred: (error, message) => console.warn("Nivra Ember:", message)
        onPlaybackStateChanged: if (playbackState === MediaPlayer.PlayingState)
            console.info("Nivra Ember: playing", sink.device.description)
    }
    function tryPlay() {
        if (started || !devices.audioOutputs.length) return
        const outputs = devices.audioOutputs
        let target = devices.defaultAudioOutput
        for (let i=0; i<outputs.length; ++i) {
            if (/fifine.*headset|headset.*fifine/i.test(outputs[i].description)) {
                target = outputs[i]
                break
            }
        }
        sink.device = target
        console.info("Nivra Ember: output", target.description)
        started = true
        song.play()
    }
    Timer {
        interval: 200
        running: !ember.started
        repeat: true
        onTriggered: ember.tryPlay()
    }
    Timer {
        interval: 3500
        running: !ember.started
        onTriggered: console.warn("Nivra Ember: no audio output available")
    }
    Component.onDestruction: song.stop()
}
