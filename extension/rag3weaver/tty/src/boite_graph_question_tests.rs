use super::*;
use serde_json::json;
#[test]
fn graph_question_accepts_a_correlated_answer_without_granting_approvals(){
    let mut b=Boite::default();
    for kind in ["approval","proposal"] {
        b.ligne(&json!({"id":format!("root/task:{kind}"),"from":"graph","kind":kind,"text":"not a question"}));
        assert!(b.premiere().is_none(),"no approval/proposal authority from graph");
    }
    b.ligne(&json!({"id":"root/task:foreign","from":"other","kind":"question","text":"unrecognised origin"}));
    assert!(b.premiere().is_none());
    let q=json!({"id":"root/task:q","from":"graph","kind":"question","text":"Quel projet ?","choices":["Aurora fixture","Borealis fixture"],"handle":"#project@17"});
    b.ligne(&q);
    let waiting=b.premiere().expect("a genuine graph question must be answerable in the ordinary TTY");
    assert_eq!(waiting.id,"root/task:q");
    let answer=reponse("root","task",waiting,"Borealis fixture",None);
    assert_eq!(answer["kind"],"answer");
    assert_eq!(answer["reply_to"],q["id"]);
    assert_eq!(answer["text"],"Borealis fixture");
    assert!(answer.get("approved").is_none(),"a question response grants no approval");
    b.ligne(&json!({"id":"root/task:a","from":"supervisor","kind":"answer","reply_to":q["id"],"by":{"kind":"human","client":"tty"}}));
    assert!(b.premiere().is_none(),"the correlated answer closes only this question");
}
