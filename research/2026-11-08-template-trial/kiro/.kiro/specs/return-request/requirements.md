# Requirements Document

## Introduction

This specification defines how a customer of Hearth & Loom, an online shop selling physical home goods to consumers in the EU, withdraws from a distance sales contract and sends the goods back. It applies Directive 2011/83/EU, Articles 9, 11, 14 and 16, and Article 11a (online withdrawal function), which Directive (EU) 2023/2673 inserted and Member States apply from 19 June 2026. Paying the customer back is the job of the Refund_Service, specified in the `refund-payment` spec. Exchanges, faulty-goods warranty claims, digital content, business customers and gift cards are out of scope.

## Glossary

- **Return_Service**: The system that records withdrawals and tracks the return of goods
- **Withdrawal_Function**: The online control through which a customer withdraws from an order (Art. 11a)
- **Period_Calculator**: The component that computes each item's withdrawal deadline and return-by date
- **Agent_Console**: The tool customer service agents use to record withdrawals received by other means and to handle exceptions
- **Inspection_Station**: The warehouse step where staff receive returned parcels and inspect each item
- **Withdrawal_Record**: One withdrawal statement: order, items and quantities, channel, date sent, date the shop received it
- **Possession_Date**: The day the customer, or a third party other than the carrier indicated by the customer, acquired physical possession of the goods, taken from the carrier's proof of delivery

## Requirements

### Requirement 1: Withdrawal Period

**User Story:** As a customer, I want to know until when I can withdraw from each item, so that I do not lose my right by mistake.

#### Acceptance Criteria

1. WHEN an item is delivered, THE Period_Calculator SHALL set its withdrawal deadline to the end of the 14th calendar day after the Possession_Date, not counting the Possession_Date itself (Art. 9(2)(b); Recital 41)
2. WHEN items of one order are delivered separately, or one item arrives in several lots or pieces, THE Period_Calculator SHALL count from the Possession_Date of the last good, lot or piece (Art. 9(2)(b)(i)-(ii))
3. WHEN a deadline falls on a Saturday, Sunday or public holiday of the delivery country, THE Period_Calculator SHALL move it to the end of the next working day (Regulation (EEC, Euratom) No 1182/71, Art. 3(4))
4. WHEN the catalogue flags an item as made to the customer's specifications or clearly personalised, THE Return_Service SHALL exclude it from withdrawal and show why (Art. 16(c), Art. 6(1)(k))

### Requirement 2: Online Withdrawal Function

**User Story:** As a customer, I want to withdraw online as easily as I ordered, so that I do not have to write a letter or call.

#### Acceptance Criteria

1. THE Withdrawal_Function SHALL be labelled "withdraw from contract here", prominently displayed on the order page, and available while any item of the order is within its withdrawal period, and for guest orders reachable without an account from the order and delivery e-mails (Art. 11a(1))
2. WHEN the customer opens the Withdrawal_Function, THE Return_Service SHALL prefill the customer's name, the order and the e-mail address for the acknowledgement, let the customer confirm or change them (Art. 11a(2)), and SHALL NOT require a reason (Art. 9(1))
3. WHEN the order contains several items, THE Return_Service SHALL let the customer select items and quantities, all selected by default, and keep unselected units withdrawable until their own deadlines
4. WHEN the statement is complete, THE Return_Service SHALL accept it only through a control labelled "confirm withdrawal" (Art. 11a(3))
5. WHEN the customer confirms, THE Return_Service SHALL create a Withdrawal_Record and e-mail an acknowledgement with its content and the date and time of submission without undue delay (Art. 11a(4))

**Note:** Policy decision: partial withdrawal is allowed per item and per unit, as Recital 37 of Directive (EU) 2023/2673 permits. Its effect on delivery costs is decided in `refund-payment`, Requirement 2.

### Requirement 3: Withdrawal by Other Means

**User Story:** As a customer service agent, I want to record withdrawals that arrive by e-mail, post or phone, so that every unequivocal statement is honoured.

#### Acceptance Criteria

1. WHEN an agent receives the model withdrawal form (Annex I(B)) or another unequivocal statement, THE Agent_Console SHALL create a Withdrawal_Record with the dates the customer sent it and the shop received it, and THE Return_Service SHALL send the acknowledgement of Requirement 2.5 (Art. 11(1))
2. WHEN a statement arrives, THE Return_Service SHALL accept it if it was sent before the deadline, even if it arrives later (Art. 11(2)), and otherwise decline it and tell the customer which deadline applied

### Requirement 4: Sending the Goods Back

**User Story:** As a customer, I want clear return instructions, so that I can send the goods back on time.

#### Acceptance Criteria

1. WHEN a Withdrawal_Record is created, THE Return_Service SHALL send return instructions stating the return address, the return-by date (14 days after the day the statement was sent) and that the customer bears the direct cost of return (Art. 14(1))
2. WHEN an item is flagged as not normally returnable by post, THE Return_Service SHALL state the return cost, or its estimated maximum, that was shown before purchase (Art. 6(1)(i); Annex I(A), note 5(b))
3. WHEN the customer enters a tracking number or uploads a carrier receipt, THE Return_Service SHALL record it as proof of sending and pass it to the Refund_Service
4. WHEN the return-by date passes with neither proof of sending nor receipt, THE Return_Service SHALL send one reminder and flag the Withdrawal_Record in the Agent_Console

**Note:** Policy decision: the customer pays return shipping and the shop does not offer to collect. Art. 14(1) puts the direct cost on the consumer when the shop has said so before purchase. Offering collection would remove the shop's right under Art. 13(3) to withhold the refund until the goods or proof of sending arrive.

### Requirement 5: Receipt and Inspection

**User Story:** As warehouse staff, I want one inspection procedure, so that diminished-value deductions are consistent and can be justified to the customer.

#### Acceptance Criteria

1. WHEN a parcel arrives, THE Inspection_Station SHALL match it to a Withdrawal_Record, record each item's receipt date, notify the Refund_Service, and complete inspection within 2 working days
2. WHEN an item is inspected, THE Inspection_Station SHALL record either "no diminished value" or "diminished value" with the handling found, photos and a proposed deduction of 10, 25, 50 or 100 percent of the item's refundable price
3. THE Inspection_Station SHALL record "no diminished value" for handling needed to establish the nature, characteristics and functioning of the goods, such as unpacking, unfolding a textile or fitting a lid to a pot (Art. 14(2))
4. WHEN a deduction is proposed, THE Return_Service SHALL apply it only after a customer service agent approves it
5. WHEN the order has no record that withdrawal information was given before purchase, THE Return_Service SHALL block every deduction for that order (Art. 14(2), Art. 6(1)(h))
6. WHEN a deduction is approved, THE Return_Service SHALL e-mail the customer the item, the handling found, the photos and the amount, and offer a dispute within 14 days that an agent reviews

**Note:** Policy decision: fixed deduction bands with photo evidence and agent approval, so that the same handling gives the same deduction. The shop sets the deduction off against the refund; Art. 14(2) makes the consumer liable but does not prescribe how the trader recovers the amount. Inspection never delays the refund deadline (`refund-payment`, Requirement 1).
