use crate::gui::mode::Mode;
pub mod gio_action;
pub mod gio_action_parameter;
pub mod gio_action_parameter_type;
pub mod gio_action_type;
use crate::gui::control::Control;
use crate::gui::controller::MAIN_CONTROLLER_GROUP_NAME;
use crate::gui::direction::Direction;
use crate::model::category::Category;
use crate::model::find::Find;
use crate::model::label::Label;
use crate::model::order::Order;
use crate::model::rank::Rank;
use crate::model::view_option::ViewOption;

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    AddCategory(String, String),   // add a new sub category under a category
    AddTag(Label),                 // add tag(s) to the selected pictures
    ApplyOrderSetting(Order),      // apply the order in which see the pictures
    ApplyViewSetting(ViewOption),  // change the view setting
    Cancel,                        // cancel current interaction
    CancelSelectionRange,          // cancel selection
    CopyName,                      // copy picture name in the clipboard
    Categorize(Category),          // change the category of the selected pictures
    DeleteSelectedPicture(String), // input a yes to deleting selected picture files
    Dismiss,                       // dismiss after presentation of an information
    EnterAddTag,                   // enter new tag(s) to add to the selected pictures
    EnterDeletePicture,            // enter delete picture interactive confirmation
    EnterExtractFileNames,         // enter file name for extraction
    EnterFind(Find),               // interactively enter criteria for finding
    EnterIndex,                    // interactively enter index to jump to
    EnterJump,                     // interactively select a picture number to jump to
    EnterLabel,                    // enter label to apply to the selected pictures
    EnterNewCategory,              // enter new category to add to the catalog
    EnterNumber,                   // interactively enter number
    EnterRemoveTag,                // enter tag(s) to remove from the selected pictures
    EnterRename,                   // enter new name for selected picture
    EnterSelect(Find),             // interactively enter criteria for selecting
    ExtractFileNames(String),      // extract all of selected file names to entered name
    Find(Find, String),            // find the first picture matching the find criteria
    FindNext,                      // find the next picture matching the current criteria
    GotoDirectory,                 // view only pictures from a sub directory
    Help,                          // display help
    JumpToIndex(i32),              // jump to picture #n
    JumpToMark(char),              // jump to picture marked a|b|…|z
    JumpToRandom,                  // jump to a random picture
    Label(Label),                  // label the selected pictures
    Mark(char),                    // set the mark a|b|…|z to the current picture
    MoveCategory(String, String),  // move the sub category under a category
    MoveFile,                      // move selected picture files
    MoveSelectedPicture(String),   // input a yes to moving selected picture files
    FocusAt(i32, i32),             // set the picture at col,row the current picture
    MoveTowards(Direction),        // move to a direction
    NextSlide,                     // move to next page in slideshow mode
    Nothing,                       // do nothing (test)
    Number(u32, u32),              // assign a number to the selected pictures, with increment
    PickCatalogChange,             // interactively select what catalog change to make
    PickChange,                    // interactively select what change to make
    PickFindOption,                // interactively select what find to make
    PickMark,                      // select a letter to associate with current picture
    PickOrderSetting,              // interactively select which order setting to apply
    PickSelectOption,              // interactively select what select to make
    PickTargetMark,                // interactively select what mark to jump to
    PickViewOption,                // interactively select what vieww setting to apply
    Quit,                          // exit from gsr
    QuitDirectory,                 // view all pictures not only sub directory
    Rank(Rank),                    // rank the selected pictures
    RedoFind,                      // return to find's first result
    RemoveCategory(String),        // remove the sub category from the catalog
    RemoveTag(Label),              // remove tag(s) from the selected pictures
    Rename(String),                // rename the selected picture file
    RepeatAction,                  // redo the last action
    RepeatRangeSelection,          // redo the last selection
    ResumeSlideShow,               // resume slide show
    SelectCategoryAddTarget(String), // select category to add another category to in the catalog
    SelectCategoryForPicture, // interactively select category to apply to the selected pictures
    SelectCategoryMoveTarget(String), // select category to move another category to in the catalog
    SelectCategoryToMove,     // select category to move in the catalog
    SelectCategoryToRemove,   // select category to remove from the catalog
    Select(Find, String),     // view only pictures matching the find criteria
    SetSelectionAll,          // set the selection to all pictures
    SetSelectionPage,         // set the seleciton to all pictures in the page
    SetSelectionRangeEnd(usize), // send the selection at the current picture
    SetSelectionRangeStart(usize), // start a selection from the current picture
    Test(String),             // test action for development test
    ToggleBlinking,           // toggle blinking of cursor under current picture
    ToggleCover,              // toggle current picture set to cover or not
    ToggleCoversView,         // set the view on off to only covers
    ToggleExpand,             // toggle how the picture in single view uses the space
    TogglePalette,            // set the palette visible on / off
    ToggleSelected,           // toggle current picture in or out the selection
    ToggleSelectedAt(i32, i32), // set the picture at col,row selected or deselected
    TogglePicturesPerRow(i32), // set the view to single / back to multiple
    ToggleSlideShow,          // set the slide show on off
    ToggleThumbnailsView,     // set the view to thumbnails / back to previous
    ToggleTwoByTwoView,       // set the view to 2x2 / back to previous
    Unlabel,                  // remove label from the selected pictures
    ViewCatalog,              // show a list of all categories
}

pub type A = Action;

impl Action {
    pub fn is_repeatable(&self) -> bool {
        matches!(
            self,
            Action::AddTag(_)
                | Action::Categorize(_)
                | Action::Label(_)
                | Action::Rank(_)
                | Action::RemoveTag(_)
                | Action::Unlabel
                | Action::Number(_, _)
        )
    }

    pub fn single_action_name(_key_name: &str, _mode: Mode) -> String {
        format!("{}.{}", MAIN_CONTROLLER_GROUP_NAME, "test")
    }
}

impl From<Control> for Action {
    fn from(control: Control) -> Self {
        match control {
            Control::BackFromDirectory => Action::QuitDirectory,
            Control::CancelEdition => Action::Cancel,
            Control::CancelRange => Action::CancelSelectionRange,
            Control::CopyName => Action::CopyName,
            Control::DeletePicture => Action::EnterDeletePicture,
            Control::Down => Action::MoveTowards(Direction::Down),
            Control::PickChange => Action::PickChange,
            Control::EnterFind => Action::PickFindOption,
            Control::EnterSelect => Action::PickSelectOption,
            Control::ExtractFileNames => Action::EnterExtractFileNames,
            Control::FindNext => Action::FindNext,
            Control::GotoDirectory => Action::GotoDirectory,
            Control::GotoMark => Action::PickTargetMark,
            Control::Help => Action::Help,
            Control::Jump => Action::EnterJump,
            Control::Left => Action::MoveTowards(Direction::Left),
            Control::MoveEndPage => Action::MoveTowards(Direction::PageEnd),
            Control::MoveFirst => Action::MoveTowards(Direction::First),
            Control::MoveLast => Action::MoveTowards(Direction::Last),
            Control::MoveNext => Action::MoveTowards(Direction::NextPage),
            Control::MovePrev => Action::MoveTowards(Direction::PrevPage),
            Control::MoveRandom => Action::JumpToRandom,
            Control::MoveStartPage => Action::MoveTowards(Direction::PageStart),
            Control::PickMark => Action::PickMark,
            Control::Quit => Action::Quit,
            Control::RankNoStar => Action::Rank(Rank::NoStar),
            Control::RankOneStar => Action::Rank(Rank::OneStar),
            Control::RankThreeStars => Action::Rank(Rank::ThreeStars),
            Control::RankTwoStars => Action::Rank(Rank::TwoStars),
            Control::RedoFind => Action::RedoFind,
            Control::RepeatRange => Action::RepeatRangeSelection,
            Control::RepeatLastAction => Action::RepeatAction,
            Control::ToggleSlideShow => Action::ResumeSlideShow,
            Control::Right => Action::MoveTowards(Direction::Right),
            Control::SetOrder => Action::PickOrderSetting,
            Control::SetView => Action::PickViewOption,
            Control::ToggleBlinking => Action::ToggleBlinking,
            Control::ToggleCoverSelection => Action::ToggleCoversView,
            Control::ToggleExpand => Action::ToggleExpand,
            Control::ToggleFullSize => Action::ApplyViewSetting(ViewOption::FullSize),
            Control::TogglePalette => Action::TogglePalette,
            Control::TogglePicturesPerRow(n) => Action::TogglePicturesPerRow(n),
            Control::ToggleSelected => Action::ToggleSelected,
            Control::ToggleSingleView => Action::TogglePicturesPerRow(1),
            Control::ToggleThumbView => Action::TogglePicturesPerRow(10),
            Control::ToggleTwoByTwoView => Action::TogglePicturesPerRow(2),
            Control::Up => Action::MoveTowards(Direction::Up),
            _ => Action::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::action::gio_action_parameter_type::GioActionParameterType;
    use crate::gui::action::gio_action_type::GioActionType;
    use crate::model::label::label_from;

    #[test]
    fn not_all_action_are_repeatable() {
        assert!(Action::Rank(Rank::ThreeStars).is_repeatable());
        assert!(Action::Label(label_from("gio_action_type")).is_repeatable());
        assert!(!Action::AddCategory("gio_action_type".into(), "bar".into()).is_repeatable());
    }

    #[test]
    fn gio_action_type_from_action() {
        let action = Action::PickChange;
        let gio_action_type = GioActionType::from(action);
        assert_eq!("pick-change", gio_action_type.name());
        assert_eq!(
            GioActionParameterType::None,
            gio_action_type.parameter_type()
        );
    }
}
