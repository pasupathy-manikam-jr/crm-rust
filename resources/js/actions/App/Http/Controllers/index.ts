import Api from './Api'
import WebFormSubmissionController from './WebFormSubmissionController'
import LocaleController from './LocaleController'
import DashboardController from './DashboardController'
import SearchController from './SearchController'
import ReportController from './ReportController'
import DuplicateController from './DuplicateController'
import SavedViewController from './SavedViewController'
import CsvController from './CsvController'
import AccountController from './AccountController'
import ContactController from './ContactController'
import LeadController from './LeadController'
import ConvertLeadController from './ConvertLeadController'
import DealController from './DealController'
import QuoteController from './QuoteController'
import QuoteApprovalController from './QuoteApprovalController'
import InboxController from './InboxController'
import WebFormController from './WebFormController'
import ProductController from './ProductController'
import SupportCaseController from './SupportCaseController'
import ContractController from './ContractController'
import ActivityController from './ActivityController'
import EmailController from './EmailController'
import NoteController from './NoteController'
import AttachmentController from './AttachmentController'
import UserController from './UserController'
import TeamController from './TeamController'
import WorkflowRuleController from './WorkflowRuleController'
import HolidayController from './HolidayController'
import MailboxController from './MailboxController'
import WebhookController from './WebhookController'
import FieldDefinitionController from './FieldDefinitionController'
import Settings from './Settings'

const Controllers = {
    Api: Object.assign(Api, Api),
    WebFormSubmissionController: Object.assign(WebFormSubmissionController, WebFormSubmissionController),
    LocaleController: Object.assign(LocaleController, LocaleController),
    DashboardController: Object.assign(DashboardController, DashboardController),
    SearchController: Object.assign(SearchController, SearchController),
    ReportController: Object.assign(ReportController, ReportController),
    DuplicateController: Object.assign(DuplicateController, DuplicateController),
    SavedViewController: Object.assign(SavedViewController, SavedViewController),
    CsvController: Object.assign(CsvController, CsvController),
    AccountController: Object.assign(AccountController, AccountController),
    ContactController: Object.assign(ContactController, ContactController),
    LeadController: Object.assign(LeadController, LeadController),
    ConvertLeadController: Object.assign(ConvertLeadController, ConvertLeadController),
    DealController: Object.assign(DealController, DealController),
    QuoteController: Object.assign(QuoteController, QuoteController),
    QuoteApprovalController: Object.assign(QuoteApprovalController, QuoteApprovalController),
    InboxController: Object.assign(InboxController, InboxController),
    WebFormController: Object.assign(WebFormController, WebFormController),
    ProductController: Object.assign(ProductController, ProductController),
    SupportCaseController: Object.assign(SupportCaseController, SupportCaseController),
    ContractController: Object.assign(ContractController, ContractController),
    ActivityController: Object.assign(ActivityController, ActivityController),
    EmailController: Object.assign(EmailController, EmailController),
    NoteController: Object.assign(NoteController, NoteController),
    AttachmentController: Object.assign(AttachmentController, AttachmentController),
    UserController: Object.assign(UserController, UserController),
    TeamController: Object.assign(TeamController, TeamController),
    WorkflowRuleController: Object.assign(WorkflowRuleController, WorkflowRuleController),
    HolidayController: Object.assign(HolidayController, HolidayController),
    MailboxController: Object.assign(MailboxController, MailboxController),
    WebhookController: Object.assign(WebhookController, WebhookController),
    FieldDefinitionController: Object.assign(FieldDefinitionController, FieldDefinitionController),
    Settings: Object.assign(Settings, Settings),
}

export default Controllers