// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include "core/DeviceModel.hpp"

#include <QElapsedTimer>
#include <QWidget>

class QCheckBox;
class QLabel;
class QListWidget;
class QProgressBar;
class QPushButton;
class QRadioButton;
class QSpinBox;
class QTableWidget;

namespace ms963wb {

class MacroTab : public QWidget {
    Q_OBJECT

public:
    explicit MacroTab(DeviceModel* model, QWidget* parent = nullptr);
    ~MacroTab() override;

    void reloadFromModel();
    void setInteractiveDialogs(bool enabled) { interactiveDialogs_ = enabled; }

    bool isRecording() const { return recording_; }
    void startRecording();
    void stopRecording();

    // Programmatic helpers (also used by unit tests)
    uint32_t createMacro(const QString& name);
    bool deleteSelectedMacro();
    void appendEvent(const MacroEvent& ev);
    size_t currentHardwareRecordCount() const;
    QString lastStatusMessage() const { return lastStatusMessage_; }

signals:
    void macrosChanged();

protected:
    bool eventFilter(QObject* watched, QEvent* event) override;

private:
    void onMacroSelectionChanged(int row);
    void onNewMacroClicked();
    void onRenameMacroClicked();
    void onDeleteMacroClicked();
    void onToggleRecordClicked();
    void onAddKeyClicked();
    void onAddDelayClicked();
    void onEditEventClicked();
    void onRemoveEventClicked();
    void onMoveUpClicked();
    void onMoveDownClicked();
    void onOptionsChanged();

    const MacroDefinition* currentMacroConst() const;
    void refreshEventTable();
    void refreshHardwareUsage();
    void updateEditorEnabled();
    void showNotice(const QString& msg, bool isWarning);

    DeviceModel* model_ = nullptr;
    bool updatingUi_ = false;
    bool interactiveDialogs_ = true;
    bool recording_ = false;
    bool hasLastRecordTime_ = false;
    QElapsedTimer recordTimer_;
    uint32_t selectedMacroId_ = 0;
    QString lastStatusMessage_;

    QListWidget* macroList_ = nullptr;
    QPushButton* newBtn_ = nullptr;
    QPushButton* renameBtn_ = nullptr;
    QPushButton* deleteBtn_ = nullptr;

    QPushButton* recordBtn_ = nullptr;
    QPushButton* addKeyBtn_ = nullptr;
    QPushButton* addDelayBtn_ = nullptr;
    QPushButton* editEventBtn_ = nullptr;
    QPushButton* removeEventBtn_ = nullptr;
    QPushButton* moveUpBtn_ = nullptr;
    QPushButton* moveDownBtn_ = nullptr;

    QTableWidget* eventTable_ = nullptr;
    QCheckBox* ignoreDelayCheck_ = nullptr;
    QRadioButton* loopUntilReleaseRadio_ = nullptr;
    QRadioButton* loopUntilClickRadio_ = nullptr;
    QRadioButton* loopTimesRadio_ = nullptr;
    QSpinBox* loopCountSpin_ = nullptr;

    QProgressBar* hwUsageBar_ = nullptr;
    QLabel* hwUsageLabel_ = nullptr;
    QLabel* noticeLabel_ = nullptr;
};

}  // namespace ms963wb
