import QtQuick

FocusScope {
    id: intro
    property real elapsed: 0
    property bool closing: false
    property real unit: height / 900
    signal finished()
    function dismiss() {
        if (closing) return
        closing = true
        music.active = false
        leave.start()
    }
    Keys.onPressed: event => { event.accepted = true; dismiss() }
    MouseArea { anchors.fill: parent; onPressed: intro.dismiss() }
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0; color: "#171115" }
            GradientStop { position: 1; color: "#0c080b" }
        }
        Image {
            anchors.fill: parent
            source: "Fireside.png"
            sourceSize.width: 2560
            fillMode: Image.PreserveAspectCrop
            opacity: 0.31
        }
    }
    NumberAnimation on elapsed { from: 0; to: 10; duration: 10000; onFinished: intro.dismiss() }
    NumberAnimation { id: leave; target: intro; property: "opacity"; to: 0; duration: 250; onFinished: intro.finished() }
    Item {
        anchors.fill: parent
        opacity: Math.min(1, intro.elapsed * 1.5)
        Repeater {
            model: 54
            Image {
                required property int index
                property int depth: index % 3
                source: "snow.png"
                width: (4 + 2 * depth) * intro.unit
                height: width
                opacity: 0.31 + depth * 0.2
                x: intro.width * ((index * 0.618034) % 1) + intro.unit * (13 + depth * 5) * Math.sin(index * 1.7 + intro.elapsed * 0.72)
                y: (intro.height * ((index * 0.414214) % 1) + intro.elapsed * intro.unit * (17 + 11 * depth)) % (intro.height + 20) - 10
            }
        }
        Image {
            source: "mark.png"
            width: 148 * intro.unit; height: width
            anchors.centerIn: parent
            anchors.verticalCenterOffset: (-37 + 18 * Math.pow(1 - Math.min(1,intro.elapsed), 3)) * intro.unit
        }
        Text {
            anchors.centerIn: parent
            anchors.verticalCenterOffset: 68 * intro.unit
            text: "NIVRA"; color: "#fff0d6"
            font.bold: true; font.letterSpacing: 11 * intro.unit; font.pixelSize: 22 * intro.unit
        }
        Repeater {
            model: 3
            Rectangle {
                required property int index
                property real pulse: 0.5 + 0.5 * Math.sin(intro.elapsed * 4 - index * 1.1)
                width: 6 * intro.unit; height: width; radius: width / 2
                color: "#ffc780"; opacity: 0.25 + 0.75 * pulse
                anchors.centerIn: parent
                anchors.horizontalCenterOffset: (index - 1) * 21 * intro.unit
                anchors.verticalCenterOffset: (129 - 5 * pulse) * intro.unit
            }
        }
    }
    Loader {
        id: music
        active: !intro.closing && Qt.application.screens.length > 0 && (Qt.application.screens.length === 1 || intro.Screen.name === Qt.application.screens[0].name)
        onStatusChanged: if (status === Loader.Error) console.warn("Nivra Ember: module failed")
        source: "Ember.qml"
    }
    Component.onCompleted: forceActiveFocus()
}
