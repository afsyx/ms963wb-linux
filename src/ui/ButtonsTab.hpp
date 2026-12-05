// SPDX-License-Identifier: AGPL-3.0-only
#pragma once

#include "core/DeviceModel.hpp"

#include <QWidget>

class QCheckBox;
class QComboBox;
class QLabel;
class QListWidget;
class QPushButton;
class QStackedWidget;

namespace ms963wb {

class ButtonsTab : public QWidget {
    Q_OBJECT

public:
    explicit ButtonsTab(DeviceModel* model, QWidget* parent = nullptr);

    void reloadFromModel();
    void refreshMacroList();

    int selectedButtonIndex() const;
    void selectButton(int index);
    bool isProfileValid() const;
    QString validationMessage() const;
    bool useHoldService() const;
    void setUseHoldService(bool enabled);

    static QString buttonDisplayName(size_t uiIndex);
    static QString describeBinding(const ButtonBinding& binding, const DeviceModel& model);

signals:
    void profileModified();
    void validationChanged(bool valid);

private:
    enum CategoryPage {
        PageBasic = 0,
        PageCombo = 1,
        PageMedia = 2,
        PageAdvanced = 3,
        PageMacro = 4,
        PageKdeKeys = 5,
    };

    void populateEditorForButton(int index);
    void applyEditorSelection();
    void updateListLabels();
    void updateValidationBanner();
    void onCaptureComboClicked();

    static CategoryPage categoryForBinding(const ButtonBinding& binding);

    DeviceModel* model_ = nullptr;
    bool updatingUi_ = false;

    QListWidget* buttonList_ = nullptr;
    QLabel* selectedTitle_ = nullptr;
    QComboBox* categoryCombo_ = nullptr;
    QStackedWidget* stack_ = nullptr;

    QComboBox* basicCombo_ = nullptr;
    QLabel* comboPreview_ = nullptr;
    QPushButton* comboCaptureBtn_ = nullptr;
    QComboBox* mediaCombo_ = nullptr;
    QComboBox* advancedCombo_ = nullptr;
    QComboBox* macroCombo_ = nullptr;
    QComboBox* kdeKeyCombo_ = nullptr;

    QCheckBox* holdServiceCheck_ = nullptr;
    QCheckBox* bounceCheck_ = nullptr;
    QLabel* validationLabel_ = nullptr;
    bool lastValid_ = true;
};

}  // namespace ms963wb
